/** 🗂️ Names the shards of the schema document index that lag behind the live schemas, without writing: `repo tools exec --light bun -- <this file>` from the workspace root. */
import { join } from "node:path";

const root = process.cwd();
const { staleSchemaIndexShardsV1 } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧪️tests/🔬️rust-package-commands/🟦️.ts"));
const stale: string[] = staleSchemaIndexShardsV1(root);
console.log(stale.length ? `stale: ${stale.join(", ")}` : "schema document index: fresh");
process.exit(stale.length ? 1 : 0);
