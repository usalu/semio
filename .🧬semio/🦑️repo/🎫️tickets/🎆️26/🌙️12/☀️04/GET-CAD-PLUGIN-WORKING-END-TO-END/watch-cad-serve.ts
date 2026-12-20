import { spawn } from "node:child_process";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { processHolderAliveV1, processIdentityForPidV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { listServeInstancesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts";

const launchPid = Number(process.argv[2]);
if (!Number.isSafeInteger(launchPid) || launchPid <= 1) throw Error("A live CAD launch PID is required");
const launch = processIdentityForPidV1(launchPid);

const workspace = process.cwd();
const cancellation = new AbortController();
for (const signal of ["SIGINT", "SIGTERM"] as const) process.once(signal, () => cancellation.abort());

let lastReport = -Infinity;
let origin: string;
for (;;) {
  if (!processHolderAliveV1(launch)) throw Error("The CAD launch exited before publishing a ready instance");
  const instance = listServeInstancesV1(workspace, "prototype").find(row => row.pid === launchPid && row.variant === "cad" && row.state === "serving");
  if (instance) {
    origin = new URL(instance.origin).origin;
    break;
  }
  const now = performance.now();
  if (now - lastReport >= 60_000) {
    console.log(`Waiting for CAD launch ${launchPid} to publish its ready instance`);
    lastReport = now;
  }
  await delay(5000, undefined, { signal: cancellation.signal });
}

const output = join(import.meta.dirname, "🗑️generated", `live-cad-browser-${launchPid}`);
const scenario = "✏️s/🔌️plugins/📐️cad/🧪️tests/⏪️time-travel/🟦️.ts";
console.log(`CAD ready at ${origin}. Running browser acceptance.`);
const browser = spawn("repo", ["dev", "time-travel", "--activated", "--scenario", scenario, "--renderer", "react", "--locales", "en,de", "--serve", origin, "--out", output], {
  cwd: workspace,
  env: { ...process.env, SEMIO_LANGUAGE: "en" },
  stdio: "inherit",
  signal: cancellation.signal,
});
process.exitCode = await new Promise<number>((resolve, reject) => {
  browser.once("error", reject);
  browser.once("exit", code => resolve(code ?? 1));
});
