import { verifyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts";
import { requireReplicaShapeV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import { writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const controller = new AbortController();
for (const signal of ["SIGINT", "SIGTERM"] as const) process.once(signal, () => controller.abort());
let nextReport = 0;
const report = await verifyV1({
  worktree: process.cwd(),
  storeRoot: "/Volumes/semio-store",
  originId: "g1-m06",
  groupId: "g1",
  concurrency: 4,
}, controller.signal, event => {
  if (event.event !== "progress" || Date.now() < nextReport) return;
  nextReport = Date.now() + 10000;
  console.log(JSON.stringify({ stage: event.stage, done: event.done, total: event.total }));
});
requireReplicaShapeV1("VerifyReport", report, "Closed replica verify report required");
const ticket = dirname(fileURLToPath(import.meta.url));
await writeFile(join(ticket, "🗑️generated", "standalone-verification.json"), JSON.stringify(report), { flag: "wx" });
console.log(JSON.stringify({ ok: report.ok, checked: report.checked, drift: report.total, refused: report.refusedTotal }));
if (!report.ok) process.exitCode = 1;
