import { statfsSync } from "node:fs";
import { resolve } from "node:path";

const [cache, laneId, agent, origin, used, minimum] = process.argv.slice(2);
const threshold = Number(minimum);
const lastUse = Number(used);
if (!cache || !laneId || !agent || !origin || !Number.isSafeInteger(lastUse) || !Number.isSafeInteger(threshold) || threshold <= 0) {
  throw Error("Exact Flow lane identity and required compiler headroom are required");
}

const laneModule = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { readLaneV1 } = await import(resolve(laneModule, "🟦️.ts"));
const { removeIdleLaneV1 } = await import(resolve(laneModule, "🏊️pool/🟦️.ts"));

/** 🧮️ Measures available bytes on the actual funded compiler filesystem. */
function freeMiB(): number {
  const space = statfsSync(cache!, { bigint: true });
  return Number(space.bavail * space.bsize / 1048576n);
}

let lastReport = "";
for (;;) {
  const now = Date.now();
  const free = freeMiB();
  if (free >= threshold) {
    console.log(JSON.stringify({ kind: "admitted", freeMiB: free, requiredMiB: threshold }));
    break;
  }
  const lane = readLaneV1(cache, laneId);
  const ownLane = lane?.id === laneId && lane.agent === agent && lane.origin === origin &&
    lane.usedMs === lastUse && lane.crates?.length === 1 && lane.crates[0] === "semio-hub-flow-component";
  if (ownLane && (lane.holdUntilMs ?? 0) <= now && removeIdleLaneV1(cache, laneId, now)) {
    console.log(JSON.stringify({ kind: "retired", lane: laneId, beforeMiB: free, afterMiB: freeMiB() }));
    continue;
  }
  const report = JSON.stringify({
    kind: "waiting",
    freeMiB: free,
    requiredMiB: threshold,
    holdUntil: ownLane && lane.holdUntilMs ? new Date(lane.holdUntilMs).toISOString() : null,
  });
  if (report !== lastReport) {
    console.log(report);
    lastReport = report;
  }
  await Bun.sleep(20000);
}
