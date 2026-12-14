/** 🏗️ Release build of the Staffage site with its own Vite configuration; reports the count of asset modules. Usage: bun build-traced.mjs <release|prototype>
 * @see ../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🏗️builder/🌐️vite/🟦️.ts */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { build } from "vite";

const mode = process.argv[2] ?? "release";
const site = resolve(import.meta.dirname, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/../..");
const module = resolve(site, "../🔨️modules/📤️export/🖊️dwg/staffage_dwg.wasm.configuration");
if (mode === "release" && readFileSync(module, "utf8").trim() !== "release") throw new Error("The DWG module is a prototype build: run SEMIO_BUILD_MODE=release repo ./📜️script.ts wasm in 🖊️dwg/📦️packages/🦀️rust first");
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
