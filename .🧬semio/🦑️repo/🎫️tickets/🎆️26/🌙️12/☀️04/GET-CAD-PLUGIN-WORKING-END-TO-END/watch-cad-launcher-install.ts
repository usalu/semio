import { homedir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { activeLauncherWithCurrentSchema } from "./cad-launcher-schema.ts";

const excluded = new Set(process.argv.slice(2));
if (!excluded.size || [...excluded].some(generation => !/^[a-f0-9]{64}$/u.test(generation))) {
  throw Error("Known stale launcher generations are required");
}
const workspace = process.cwd();
const pointer = join(homedir(), ".local", "share", "semio", "repo", "current.json");
const cancellation = new AbortController();
const env = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_REPO_INSTALL_SOURCE: "live" };
let active: ReturnType<typeof Bun.spawn> | undefined;
for (const signal of ["SIGINT", "SIGTERM"] as const) {
  process.once(signal, () => {
    cancellation.abort();
    active?.kill(signal);
  });
}
const wait = (time: number) => delay(time, undefined, { signal: cancellation.signal });
const admittedCapacity = async (): Promise<number | undefined> => {
  const request = Bun.spawn(["repo", "capacity", "status", "--json"], { env, stdout: "pipe", stderr: "ignore" });
  active = request;
  const [stdout, exit] = await Promise.all([new Response(request.stdout).text(), request.exited]);
  active = undefined;
  if (exit !== 0) return undefined;
  const headroom = JSON.parse(stdout).evaluation?.headroomMegabytes;
  return Number.isFinite(headroom) ? headroom : undefined;
};
const reservationMegabytes = 2048;
let nextReport = 0;
for (;;) {
  cancellation.signal.throwIfAborted();
  const current = await activeLauncherWithCurrentSchema(pointer, workspace, excluded);
  if (current !== undefined) {
    console.log("The current-schema repo generation is active.");
    break;
  }
  const headroom = await admittedCapacity();
  if (headroom !== undefined && headroom >= reservationMegabytes) {
    cancellation.signal.throwIfAborted();
    console.log("Observed enough headroom to request managed installer admission.");
    const installer = Bun.spawn(["repo", "run", "repo-mcp:install"], {
      env, stdin: "inherit", stdout: "inherit", stderr: "inherit",
    });
    active = installer;
    const verdict = await installer.exited;
    active = undefined;
    if (verdict !== 0 && verdict !== 75) {
      process.exitCode = verdict;
      break;
    }
    await wait(30000);
    continue;
  }
  if (Date.now() >= nextReport) {
    console.log(headroom === undefined
      ? "Waiting for a native repo capacity sample."
      : `Waiting for managed repo installer headroom. Observed ${headroom} MB for a ${reservationMegabytes} MB request.`);
    nextReport = Date.now() + 60000;
  }
  await wait(15000);
}
