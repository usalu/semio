import { readFileSync, readdirSync } from "node:fs";
import { dirname } from "node:path";
import { mergeRetainedAttemptV1, observeRetainedFileV1, retainedBatchBytesV1, retainedUnitOfV1, type RetainedAttemptV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts";
import { unitOutputNamesV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";

/** 🔬️ Replays the retained-credit witness over the recorded units of finished component runs. */
const context = { lane: "lane", source: "source", toolchain: "toolchain" };
let attempt: RetainedAttemptV1 | undefined;
const keys = new Set<string>();
for (const path of process.argv.slice(2)) {
  const rows = (JSON.parse(readFileSync(path, "utf8")) as { units: { key: string; artifact: string }[] }).units;
  const units = rows.flatMap((unit) => { keys.add(unit.key); const directory = dirname(unit.artifact), row = retainedUnitOfV1(unit.key, directory, unitOutputNamesV1(unit.artifact, readdirSync(directory))); return row === undefined ? [] : [row]; });
  console.log(path.split("/").at(-3), rows.length, "recorded", units.length);
  attempt = mergeRetainedAttemptV1(attempt, { ...context, units });
}
const charges = [...keys].map((key) => ({ key, bytes: 1 << 30 }));
console.log("credit MiB", retainedBatchBytesV1({ bytes: 2 ** 50, charges }, context, attempt, observeRetainedFileV1).credit / 1024 ** 2);
