/** 🧵️ Refuses a shard worker that its own source no longer produces; the published file carries no receipt that would say so.
 * <bun> <this file> <tree> */
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

export async function assertShardCurrentV1(tree: string, published = join(tree, ".cache/b/p/m/browser/release/modules/🧵️shard/🟨️shard-worker.js")): Promise<void> {
  const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
  const { shardWorkerPublicationV1 } = await import(pathToFileURL(join(tree, owner)).href);
  const state = shardWorkerPublicationV1(existsSync(published) ? readFileSync(published, "utf8") : undefined);
  if (state !== "current") throw new Error(`The shard worker is ${state}: regenerate it from ${owner} / Der Shard-Worker ist nicht aktuell.`);
}

if (import.meta.main) await assertShardCurrentV1(resolve(process.argv[2]!));
