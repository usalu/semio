/** 📌️ Reads, without writing, which of two generations the consumer registry holds and through which provider links. */
import { join, resolve } from "node:path";

const repository = resolve(import.meta.dir.slice(0, import.meta.dir.indexOf("/.🧬semio/")));
const consumers = await import(join(repository, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔗️consumers/🟦️.ts"));
const store = join(repository, ".cache/b/d/m"), pins = consumers.readDependencyConsumerPinsV1(store);
console.log(JSON.stringify({ readable: pins !== undefined, consumers: pins?.consumers?.map((row: { keys: string[] }) => row.keys.map((key) => key.slice(0, 8))), bound: pins?.bound.map((key: string) => key.slice(0, 8)) }));
for (const key of pins?.bound ?? []) console.log(key.slice(0, 8), "->", consumers.dependencyGenerationProvidersV1(store, key).map((provider: string) => provider.slice(0, 8)).join(" "));
