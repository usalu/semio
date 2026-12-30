/** 🧹️ Compares the patched retention decision with the patched Python oracle over every case, in a mirror given as first argument. */
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const folder = join(process.argv[2]!, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent");
const core = await import(join(folder, "🟦️.ts"));
const cases = JSON.parse(readFileSync(join(folder, "🧪️tests/🔣️.json"), "utf8")).collect;
const oracle = spawnSync("python3", ["-I", join(folder, "🧪️tests/🐍️.py"), "collect"], { input: JSON.stringify(cases), encoding: "utf8" });
if (oracle.status !== 0) throw new Error(oracle.stderr);
const expected = JSON.parse(oracle.stdout);
let failed = 0;
for (const [index, row] of cases.entries()) {
  const pointers = row.pointers.map((pointer: { retired: unknown }, at: number) => ({ ...core.sealConcurrentPointerV1(null, "scope-" + at, "f".repeat(64), 0, 0), retired: pointer.retired }));
  const actual = core.concurrentCollectionV1({ ...row, pointers });
  if (JSON.stringify({ collect: actual.collect, keep: actual.keep }) !== JSON.stringify({ collect: expected[index].collect, keep: expected[index].keep })) { failed++; console.log("differs:", row.name, JSON.stringify(actual), JSON.stringify(expected[index])); }
  if (row.name.startsWith("an unfinished") || row.name.startsWith("it goes last")) console.log(row.name, "->", JSON.stringify(actual.collect.map((name: string) => name[0])));
}
console.log(`${cases.length - failed}/${cases.length} agree`);
