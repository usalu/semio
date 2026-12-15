import { resolve } from "node:path";
import { build } from "vite";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
const staffage = resolve(import.meta.dirname, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
process.env.SEMIO_VITE_CACHE_DIRECTORY = `${repositoryCachePartitionRootDataV1(resolve(staffage, "../../.."), "products")}/vite-staffage-split`;
const keep = setInterval(() => console.log("alive", process.memoryUsage().rss >> 20, "MB"), 30000);
try {
  const out = await build({ configFile: resolve(staffage, "🌐️site/🏗️builder/🌐️vite/🟦️.ts"), mode: "release", logLevel: "info", build: { write: false } });
  console.log("built", Array.isArray(out) ? out.length : Object.keys(out as object));
} catch (e) { console.log("ERR", String((e as Error).message).slice(0, 800)); }
clearInterval(keep);
