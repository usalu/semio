import { open, writeFile } from "node:fs/promises";
import { setTimeout as pause } from "node:timers/promises";
import { observeTreeMegabytesV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";

const [logPath, reportPath] = process.argv.slice(2);
if (!logPath || !reportPath) throw new Error("Provide an owned gate log and a fresh report path");
const queuedDeadline = Date.now() + 30 * 60 * 1000;
const messages: string[] = [];

async function gateOwner(): Promise<number | null> {
  const file = await open(logPath, "r");
  try {
    const { size } = await file.stat();
    const buffer = Buffer.alloc(Math.min(size, 64 * 1024));
    const { bytesRead } = await file.read(buffer, 0, buffer.length, size - buffer.length);
    for (const row of buffer.toString("utf8", 0, bytesRead).split("\n")) {
      try {
        const { supervisorPid, serverPid, browserGatePid } = JSON.parse(row);
        if ([supervisorPid, serverPid, browserGatePid].every(pid => Number.isSafeInteger(pid) && pid > 0)) return supervisorPid;
      } catch {}
    }
    return null;
  } finally {
    await file.close();
  }
}

let owner = await gateOwner();
while (owner === null && Date.now() < queuedDeadline) {
  await pause(2_000);
  owner = await gateOwner();
}
if (owner === null) throw new Error("The owned browser gate did not start during the observation window");
const started = performance.now();
const samples: { elapsedMs: number; megabytes: number }[] = [];
while (performance.now() - started <= 16 * 60 * 1000) {
  const megabytes = await observeTreeMegabytesV1(owner, undefined, undefined, undefined, message => {
    if (!messages.includes(message)) messages.push(message);
  });
  if (megabytes === null) break;
  samples.push({ elapsedMs: Math.round(performance.now() - started), megabytes });
  await pause(2_000);
}
const peakMegabytes = samples.reduce((peak, sample) => Math.max(peak, sample.megabytes), 0);
await writeFile(reportPath, JSON.stringify({ owner, peakMegabytes, samples, messages }, null, 2) + "\n", { flag: "wx" });
console.log(`${samples.length} browser process-tree samples; peak ${peakMegabytes} MiB`);
