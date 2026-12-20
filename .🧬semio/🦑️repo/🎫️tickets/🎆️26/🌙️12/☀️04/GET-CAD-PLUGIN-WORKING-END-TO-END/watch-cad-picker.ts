import { spawn } from "node:child_process";
import { ensureRepositoryBrowserPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { processHolderAliveV1, processIdentityForPidV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { listServeInstancesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts";

const pid = Number(process.argv[2]);
const run = process.argv[3];
if (!Number.isSafeInteger(pid) || pid <= 1 || !run || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(run)) throw Error("The current CAD launcher PID and run ID are required");
const owner = processIdentityForPidV1(pid);
const workspace = process.cwd();
const log = join(workspace, ".cache", "f", "runs", run, "output.log");
const abort = new AbortController();
for (const signal of ["SIGINT", "SIGTERM"] as const) process.once(signal, () => abort.abort());

console.log("Waiting for the activated CAD journey before exercising its toolbar picker.");
let origin: string;
for (;;) {
  if (!processHolderAliveV1(owner)) throw Error("The selected CAD launcher stopped before picker verification");
  const ready = listServeInstancesV1(workspace, "prototype").find(row => row.pid === pid && row.variant === "cad" && row.state === "serving");
  const file = Bun.file(log);
  const recent = await file.slice(Math.max(0, file.size - 262144)).text();
  const verdict = /^CAD browser acceptance exited (\d+)/mu.exec(recent);
  if (ready && verdict) {
    origin = new URL(ready.origin).origin;
    break;
  }
  await delay(5000, undefined, { signal: abort.signal });
}

const page = new URL("/", origin);
for (const [name, value] of [["plugin", "cad"], ["role", "editor"], ["example", "default"]]) page.searchParams.set(name, value);
console.log(`Starting the file chooser against ${origin}.`);
const environment = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_PROBE_URL: page.href };
ensureRepositoryBrowserPathV1(workspace, environment);
const child = spawn("repo", ["tools", "exec", "--light", "node", "--", join(import.meta.dirname, "cad-picker-smoke.mjs")], {
  cwd: workspace, stdio: "inherit", signal: abort.signal,
  env: environment,
});
process.exitCode = await new Promise<number>((resolve, reject) => {
  child.once("error", reject);
  child.once("exit", code => resolve(code ?? 1));
});
