/** 🏗️ Release build of the Staffage site with its own Vite configuration; reports the count of asset modules. Usage: bun build-traced.mjs <release|prototype>
 * @see ../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🏗️builder/🌐️vite/🟦️.ts */
import { resolve } from "node:path";
import { build } from "vite";

const mode = process.argv[2] ?? "release";
const site = resolve(import.meta.dirname, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/../..");
const started = Date.now();
let assets = 0;
process.chdir(site);
await build({
  configFile: resolve(site, "🏗️builder/🌐️vite/🟦️.ts"),
  mode,
  plugins: [{
    name: "asset-trace",
    moduleParsed(info) {
      if (info.id.includes("staffage-asset:")) assets++;
    },
  }],
});
console.log(`[DEBUG] built ${mode} in ${((Date.now() - started) / 1000).toFixed(1)} s, ${assets} asset modules`);
