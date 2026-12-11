import { loadCatalogTaxonomy, validateTaxonomy } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import { renderWgpuBrowserBundles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📽️projection/🟦️.ts";

const taxonomy = loadCatalogTaxonomy();
const findings = validateTaxonomy(taxonomy);
if (findings.length) throw new Error(JSON.stringify(findings));
console.log("Catalog taxonomy authority: PASS");
const profile = taxonomy.generatorContracts["wgpu-frame-worker"].packageGeneration.browserProfile;
const browser = await renderWgpuBrowserBundles(process.cwd(), profile, { taxonomy });
console.log(`WGPU browser closure: PASS (${browser.nodes.length} entries, ${browser.inputs.length} inputs)`);
