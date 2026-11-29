#!/usr/bin/env repo
import { createReadStream, existsSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { announcedRunIdentityV1, announcedUnitIdentityV1, unitGraphIdentityV1, type CargoUnitGraphV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";

const [directory, ...previousLogs] = process.argv.slice(2);
if (!directory) throw Error("Pass the active native Cargo attempt's log directory and optional older Cargo JSONL logs");
const graph = JSON.parse(readFileSync(join(directory, "unit-graph-prototype-00.json"), "utf8")) as CargoUnitGraphV1;
const target = "wasm32-wasip2";

async function readArtifacts(path: string, announced: Set<string>) {
  const lines = createInterface({ input: createReadStream(path, { end: statSync(path).size - 1 }), crlfDelay: Infinity });
  for await (const line of lines) {
    if (!line.startsWith('{"reason":"compiler-artifact"') && !line.startsWith('{"reason":"build-script-executed"')) continue;
    if (!line.endsWith("}")) continue;
    const record = JSON.parse(line);
    if (record.reason === "compiler-artifact" && record.filenames.length && record.filenames.every((file: string) => existsSync(file))) {
      announced.add(announcedUnitIdentityV1(record, target));
    }
    if (record.reason === "build-script-executed" && existsSync(record.out_dir)) {
      announced.add(announcedRunIdentityV1(record.package_id, record.out_dir, target));
    }
  }
}

const announced = new Set<string>();
await readArtifacts(join(directory, "cargo-prototype-00.jsonl"), announced);
const historical = new Set<string>();
for (const path of previousLogs) await readArtifacts(path, historical);

const closures = graph.roots.map(root => {
  const units = new Map<string, CargoUnitGraphV1["units"][number]>();
  const walked = new Set<number>();
  const pending = [root];
  while (pending.length) {
    const index = pending.pop()!;
    if (walked.has(index)) continue;
    walked.add(index);
    const unit = graph.units[index]!;
    units.set(unitGraphIdentityV1(unit), unit);
    for (const dependency of unit.dependencies) pending.push(dependency.index);
  }
  return { root: graph.units[root]!.target.name, units };
});

for (const { root, units } of closures) {
  const missing = [...units].filter(([identity]) => !announced.has(identity));
  const frontier = missing.filter(([, unit]) => unit.dependencies.every(({ index }) => announced.has(unitGraphIdentityV1(graph.units[index]!))));
  const onlyThisRoot = missing.filter(([identity]) => closures.every(other => other.root === root || !other.units.has(identity)));
  console.log(JSON.stringify({ root, total: units.size, announced: units.size - missing.length, remaining: missing.length,
    compiler: missing.filter(([, unit]) => unit.mode !== "run-custom-build").length, onlyThisRoot: onlyThisRoot.length,
    ...(previousLogs.length ? { matchingHistoricalOutputs: missing.filter(([identity]) => historical.has(identity)).length } : {}),
    readyToCompile: frontier.slice(0, 12).map(([, unit]) => unit.target.name) }));
}
