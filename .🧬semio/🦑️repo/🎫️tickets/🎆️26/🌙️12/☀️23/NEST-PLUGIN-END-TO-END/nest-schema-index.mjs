// 🗂️ Writes nest's shard of the mutation schema index when it is missing or old, with the generator's own reader. Usage (repo root): bun <this file>
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd(), derive = "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive", plugin = "✏️s/🔌️plugins/🪺️nest";
const { schemaDocumentIndex, schemaIndexIgnoredNamesV1, SCHEMA_INDEX_DIRECTORY } = await import(pathToFileURL(join(root, derive, "🗂️schema-index/🟦️.ts")).href);
const rows = [...schemaDocumentIndex(join(root, plugin), schemaIndexIgnoredNamesV1(root), root)].map(([id, path]) => [id, relative(root, path).normalize("NFC")]).sort(([left], [right]) => Buffer.compare(Buffer.from(left), Buffer.from(right)));
const text = JSON.stringify({ schema: "semio.dsl.mutation-schema-document-index-shard/v1", root: plugin, documents: Object.fromEntries(rows) }, null, 2) + "\n";
const shard = join(root, SCHEMA_INDEX_DIRECTORY, `${plugin}.json`), before = existsSync(shard) ? readFileSync(shard, "utf8") : undefined;
if (before !== text) writeFileSync(shard, text);
console.log(before === undefined ? "nest schema index: was missing, written" : before === text ? "nest schema index: current" : "nest schema index: was old, written", rows.length, "documents");
