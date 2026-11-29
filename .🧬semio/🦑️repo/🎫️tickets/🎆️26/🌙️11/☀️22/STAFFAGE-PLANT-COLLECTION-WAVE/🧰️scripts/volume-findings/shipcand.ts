/** 🚢 Ships a candidate (🗑️generated/<generator folder>/<id>/🔣️.json) into the catalog: the catalog file keeps its own `tags` (objects with id and title), everything else comes from the candidate; serialised as the generators do (JSON.stringify, one line). Usage: bun shipcand.ts <generator folder, e.g. PW-08> <id> [--write]; prints the top-level keys that change. */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [folder, id] = [process.argv[2]!, process.argv[3]!];
const K = join(import.meta.dir, "../..");
const catalog = join(K, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation", id, "🔣️.json");
const candidate = JSON.parse(readFileSync(join(K, "🗑️generated", folder, id, "🔣️.json"), "utf8"));
const shipped = JSON.parse(readFileSync(catalog, "utf8"));
candidate.asset.tags = shipped.asset.tags;
const changed = Object.keys(candidate.asset).filter((key) => JSON.stringify(candidate.asset[key]) !== JSON.stringify(shipped.asset[key]));
console.log("changed:", changed.join(", "));
console.log("format identical for the unchanged document:", readFileSync(catalog, "utf8") === `${JSON.stringify(shipped)}\n`);
if (process.argv.includes("--write")) { writeFileSync(catalog, `${JSON.stringify(candidate)}\n`); console.log("written", catalog); }
