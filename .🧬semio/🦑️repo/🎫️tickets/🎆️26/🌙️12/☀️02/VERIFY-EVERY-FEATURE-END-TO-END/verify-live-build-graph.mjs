import { fileURLToPath } from "node:url";
import { runGraphLawsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔁️graph-laws/🟦️.ts";

const root = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const report = await runGraphLawsV1(root, { signal: AbortSignal.timeout(180_000) });
const byCode = {};
for (const finding of report.findings) byCode[finding.code] = (byCode[finding.code] ?? 0) + 1;
const path = new URL("./🗑️generated/live-build-graph-laws.json", import.meta.url);
await Bun.write(path, JSON.stringify(report, null, 2));
console.log(JSON.stringify({ errors: report.errors, warnings: report.warnings, blocking: report.blocking.length, tasks: report.tasks, edges: report.edges, byCode }));
