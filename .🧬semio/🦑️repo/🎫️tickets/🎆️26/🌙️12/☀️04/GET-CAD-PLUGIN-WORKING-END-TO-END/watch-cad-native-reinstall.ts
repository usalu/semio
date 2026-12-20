import { readFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const staleGenerations = new Set(process.argv.slice(2));
if (!staleGenerations.size || [...staleGenerations].some(generation => !/^[a-f0-9]{64}$/u.test(generation))) {
  throw Error("At least one stale repo generation is required");
}
const cancellation = new AbortController();
const active = new Set<ReturnType<typeof Bun.spawn>>();
for (const signal of ["SIGINT", "SIGTERM"] as const) {
  process.once(signal, () => {
    cancellation.abort();
    for (const child of active) child.kill(signal);
  });
}
const start = (args: string[]) => {
  cancellation.signal.throwIfAborted();
  const child = Bun.spawn(["repo", ...args], {
    stdin: "inherit", stdout: "inherit", stderr: "inherit",
    env: { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_FLEET_FETCH: "off", CARGO_BUILD_JOBS: "1" },
  });
  active.add(child);
  void child.exited.then(() => active.delete(child));
  return child;
};

const pointer = join(homedir(), ".local", "share", "semio", "repo", "current.json");
const wait = () => delay(5000, undefined, { signal: cancellation.signal });
console.log("Waiting for the managed installer to activate a new repo generation.");
for (;;) {
  const snapshot = await readFile(pointer, "utf8").catch(() => undefined);
  const generation = snapshot && JSON.parse(snapshot).generation;
  if (typeof generation === "string" && /^[a-f0-9]{64}$/u.test(generation) && !staleGenerations.has(generation)) {
    console.log(`Changed repo generation ${generation.slice(0, 12)}`);
    break;
  }
  await wait();
}

const check = await start([
  "cargo", "--store=isolated", "--configuration=prototype", "--", "check", "-j", "1", "--keep-going",
  "--locked", "--tests", "-p", "semio-s-artifact-cad-cad-io", "-p", "semio-s-artifact-cad-cad-model",
  "-p", "semio-s-artifact-cad-cad-spatial-archive", "--manifest-path", "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.toml",
]).exited;
console.log(`CAD locked check exited ${check}`);
if (check !== 0) process.exitCode = check;
else {
  const watch = (file: string) => start(["tools", "exec", "--light", "bun", "--", join(import.meta.dirname, file), "--now"]).exited;
  const laws = await watch("watch-cad-native-targets.ts");
  console.log(`CAD focused laws exited ${laws}`);
  if (laws !== 0) process.exitCode = laws;
  else process.exitCode = await watch("watch-cad-wgpu-folders.ts");
}
