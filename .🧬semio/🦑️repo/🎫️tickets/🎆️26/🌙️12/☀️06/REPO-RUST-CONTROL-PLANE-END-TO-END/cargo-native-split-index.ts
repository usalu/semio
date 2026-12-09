import { writeFileSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { schemaIndexShardPlanV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-index/🟦️.ts";

const root = resolve(import.meta.dirname, "../../../../../../..");
const plan = schemaIndexShardPlanV1(root);
for (const shard of plan.shards) {
  if (!shard.root.includes("🦑️repo/🔨️modules/📚️library") || shard.root.includes("/📚️library/")) continue;
  const path = join(root, shard.path);
  if (readFileSync(path, "utf8") !== shard.text) { writeFileSync(path, shard.text); console.log("rewrote", shard.path); }
}
console.log("stale", plan.staleRemovals.length);
