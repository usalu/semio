/** 📇️ Writes only the trinity shard of the mutation schema-document index with the generator's own walk. */
import { writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { schemaDocumentIndex, schemaIndexIgnoredNamesV1, schemaIndexShardPathV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-index/🟦️.ts";

const repo = process.cwd();
const root = "✏️s/🔌️plugins/🔱️trinity";
const found = [...schemaDocumentIndex(join(repo, root), schemaIndexIgnoredNamesV1(repo), repo)].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
const documents = Object.fromEntries(found.map(([id, path]) => [id, relative(repo, path).normalize("NFC")]));
writeFileSync(join(repo, schemaIndexShardPathV1(root)), `${JSON.stringify({ schema: "semio.dsl.mutation-schema-document-index-shard/v1", root, documents }, null, 2)}\n`);
