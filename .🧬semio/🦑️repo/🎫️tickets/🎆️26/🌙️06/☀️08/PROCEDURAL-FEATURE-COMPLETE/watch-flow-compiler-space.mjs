import { lstatSync, readFileSync, statfsSync } from "node:fs";
import { setTimeout as delay } from "node:timers/promises";

const [root, metadata, threshold] = process.argv.slice(2);
const minimum = BigInt(threshold);
const deadline = Date.now() + 25 * 60 * 1000;
const device = lstatSync(root).dev;
while (true) {
  const now = Date.now();
  if (lstatSync(root).dev !== device) throw new Error("Compiler image identity changed");
  const filesystem = statfsSync(root, { bigint: true });
  const free = filesystem.bavail * filesystem.bsize;
  const lane = lstatSync(metadata, { throwIfNoEntry: false });
  if (lane && !lane.isFile()) throw new Error("Compiler lane metadata is not a regular file");
  const hold = lane ? JSON.parse(readFileSync(metadata, "utf8")).holdUntilMs : null;
  const status = free >= minimum ? "space-observed" : hold === null || (Number.isFinite(hold) && hold <= now) ? "owner-recheck" : now >= deadline ? "monitor-expired" : "waiting";
  console.log(JSON.stringify({ at: new Date(now).toISOString(), status, freeBytes: Number(free), minimumBytes: Number(minimum), holdUntil: Number.isFinite(hold) ? new Date(hold).toISOString() : null }));
  if (status !== "waiting") break;
  await delay(Math.min(30000, deadline - now));
}
