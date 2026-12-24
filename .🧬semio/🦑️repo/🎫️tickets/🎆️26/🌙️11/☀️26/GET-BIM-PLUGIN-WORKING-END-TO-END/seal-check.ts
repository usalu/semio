/** 🏛️ Seals the compiler wrapper into a scratch folder under the tooling preload and shows the sealed lookup's environment comparison.
 * usage: SEMIO_TOOLING_ROOT=<root> PRELOAD=<preload file> repo tools exec --light bun -- <this file> <scratch-dir> */
import {readFileSync} from "node:fs";
import {join, resolve} from "node:path";

await import(resolve(import.meta.dir, process.env.PRELOAD!));
const live = resolve(import.meta.dir, "../../../../../../.."), cache = join(live, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache");
const {sealModulesV1} = await import(join(cache, "🏛️seal/🟦️.ts"));
const sealed = sealModulesV1(process.argv[2]!, [join(cache, "📜️script.ts"), join(cache, "🏁️entry.ts")]) as {digest: string; directory?: string};
const directory = sealed.directory ?? join(process.argv[2]!, "sealed", sealed.digest);
const store = readFileSync(join(directory, "🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts"), "utf8");
console.log("[seal]", sealed.digest, store.match(/entry\.environment\.some\(row=>\{.{0,90}/u)?.[0]);
process.exit(0);
