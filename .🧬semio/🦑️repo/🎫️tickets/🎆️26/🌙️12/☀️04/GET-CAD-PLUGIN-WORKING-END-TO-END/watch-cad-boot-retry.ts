import { stat, statfs } from "node:fs/promises";
import { dirname, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const mount = process.argv[2];
const waitingLane = process.argv[3];
const runId = process.env.SEMIO_RUN_ID;
if (!mount || !/^[a-z0-9]+$/u.test(waitingLane ?? "") || !runId) {
  throw Error("The compiler mount, held lane and managed run are required");
}
const laneRoot = join(mount, "u", "l");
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
  const child = Bun.spawn(["repo", ...args], { stdin: "inherit", stdout: "inherit", stderr: "inherit" });
  active.add(child);
  void child.exited.then(() => active.delete(child));
  return child;
};

type Registry = { holders: Array<{ resource: string; class: string; pid: number }> };
const mib = 1024 * 1024;
const predictedAndReserve = 6640 * mib;
let lastReport = -Infinity;
let sawHeldLane = false;
let clearSince: number | undefined;
for (;;) {
  cancellation.signal.throwIfAborted();
  const [volume, root, parent] = await Promise.all([statfs(mount), stat(mount), stat(dirname(mount))]);
  const mounted = root.dev !== parent.dev;
  const free = mounted ? volume.bavail * volume.bsize : 0;
  const query = Bun.spawn(["repo", "leases", "status", "--all", "--json"], { stdout: "pipe", stderr: "ignore" });
  active.add(query);
  void query.exited.then(() => active.delete(query));
  const output = await new Response(query.stdout).text();
  const registry = await query.exited === 0 ? JSON.parse(output) as Registry[] : [];
  const cargo = registry.flatMap(row => row.holders).filter(holder => (
    holder.resource.includes(laneRoot + "/") && holder.class === "cargo-coordination"
  ));
  const held = cargo.some(holder => holder.resource.includes(join(laneRoot, waitingLane)));
  sawHeldLane ||= held;
  const clear = registry.length > 0 && mounted && !cargo.length && (free >= predictedAndReserve || sawHeldLane);
  clearSince = clear ? clearSince ?? Date.now() : undefined;
  if (clearSince !== undefined && Date.now() - clearSince >= 60000) {
    console.log("No compiler holds the mount. Continuing to managed storage admission.");
    break;
  }
  if (Date.now() - lastReport >= 60000) {
    lastReport = Date.now();
    console.log(`CAD retry is waiting for compiler storage. ${Math.floor(free / mib)} MiB free, compiler holders ${[...new Set(cargo.map(holder => holder.pid))].join(", ") || "none observed"}.`);
  }
  await delay(15000, undefined, { signal: cancellation.signal });
}

const serve = start(["dev", "playground", "cad", "react", "prototype"]);
console.log(`CAD launch PID ${serve.pid}`);
const watch = (file: string, ...args: string[]) =>
  start(["tools", "exec", "--light", "bun", "--", join(import.meta.dirname, file), ...args]);
const journey = watch("watch-cad-serve.ts", String(serve.pid));
const picker = watch("watch-cad-picker.ts", String(serve.pid), runId);
const native = watch("watch-cad-native.ts", join(".cache", "f", "runs", runId, "output.log"), "--serial");
const regression = watch("watch-cad-bytes.ts", runId);
const browser = await journey.exited;
console.log(`CAD browser acceptance exited ${browser}`);
const pickerVerdict = await picker.exited;
console.log(`CAD browser picker exited ${pickerVerdict}`);
const stopServing = serve.exitCode === null && serve.signalCode === null;
if (stopServing) serve.kill("SIGTERM");
const [serveVerdict, nativeVerdict, regressionVerdict] = await Promise.all([serve.exited, native.exited, regression.exited]);
process.exitCode = browser || pickerVerdict || nativeVerdict || regressionVerdict || (stopServing ? 0 : serveVerdict);
