/** 📦️ Materializes only the owned Remodel component into a verified static shell. */
import assert from "node:assert/strict";
import { join, resolve } from "node:path";

const [output, modules, source, shell] = process.argv.slice(2);
assert.ok(output && modules && source && shell);
const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const { productionBrowserSources } = await import(resolve(shell, os, "🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts"));
const { copyBrowserArtifacts } = await import(resolve(source, os, "🔌️plugin/🌐️browser-bundle/📦️distribution/🟦️.ts"));
const declaration = {
  version: 1,
  profile: "release",
  components: [
    { pluginId: "remodel", role: "plugin", cratePath: "🌎️hub/🧩️compositions/📸️remodel/🧩️component/📦️packages/🦀️rust", directoryName: "📸️remodel" },
  ],
};
const candidates = productionBrowserSources(shell, declaration).filter(entry => entry.destination === "🔌️plugin-modules/📸️remodel");
assert.equal(candidates.length, 1);
const [component] = candidates;
const count = await copyBrowserArtifacts(output, [{ ...component, root: join(modules, "📸️remodel") }], { gzipComponentCores: true });
assert.ok(count > 0);
console.log("Materialized", count, "component files");
