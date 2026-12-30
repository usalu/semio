import {readFileSync, readdirSync} from "node:fs";
import {join, resolve} from "node:path";

const root = "/Volumes/SemioBuild/state/b/r/m/components/runs";
const driver = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass";
const {readRunOwnerV1, runOwnerStateV1} = await import(resolve(driver, "🏃️run-owner/🟦️.ts"));
const {retireStaleRunsV1} = await import(resolve(driver, "💾️storage-gate/🧹️stale-runs/🟦️.ts"));
const obsolete = new Set(["wIjxBga", "wdVtL8v"]);
const nest = "🌎️hub/🧩️compositions/🪺️nest/🧩️component/📦️packages/🦀️rust/Cargo.toml";
for (const name of readdirSync(root).filter(name => obsolete.has(name))) {
  const run = join(root, name);
  const dirs = readdirSync(join(run, "w"), {withFileTypes: true}).filter(entry => entry.isDirectory());
  const sources = dirs.filter(entry => !entry.name.endsWith(".linked"));
  if (dirs.some(entry => entry.name.endsWith(".linked") && !sources.some(source => `${source.name}.linked` === entry.name)))
    throw Error(`The run contains an unbound linked directory: ${name}`);
  if (!sources.length || sources.some(source => JSON.parse(readFileSync(join(run, "w", source.name, ".semio-artifact.json"), "utf8")).owner !== nest))
    throw Error(`The run no longer holds only the superseded Nest component: ${name}`);
  const state = runOwnerStateV1(readRunOwnerV1(run));
  if (state !== "settled") throw Error(`The run is not settled: ${name}`);
}
const preserve = readdirSync(root).filter(name => !obsolete.has(name));
console.log(await retireStaleRunsV1(root, preserve));
