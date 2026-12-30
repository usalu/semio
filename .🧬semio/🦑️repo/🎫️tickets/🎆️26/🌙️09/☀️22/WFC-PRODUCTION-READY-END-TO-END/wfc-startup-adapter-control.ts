/** 🧪️ Creates a synthetic five-route package solely to validate the startup runner and local adapter. */
import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { productLabelCataloguesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🏷️catalogues/🟦️.ts";
import { resolveLabelV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🏷️labels/🟦️.ts";
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json" with { type: "json" };
import cases from "./wfc-browser-cases.json" with { type: "json" };
const root = join(import.meta.dir, "🗑️generated", "synthetic-startup-control"), workspace = resolve(import.meta.dir, "../../../../../../..");
await mkdir(root, { recursive: true });
for (const editor of site.editors) {
  const scenario = cases.variants.find(row => row.variant === editor.variant)!;
  const catalogue = productLabelCataloguesV1(workspace, { examples: { kind: "rust-examples", directory: scenario.examples.directory } });
  const labels = Object.fromEntries(["en", "de"].map(locale => [locale, resolveLabelV1(catalogue, "examples:examples[" + editor.example + "].label", locale)]));
  const folder = join(root, editor.variant); await mkdir(folder, { recursive: true });
  const html = `<!doctype html><html><body><script type="application/json" id="semio-site">${JSON.stringify({current: editor.variant})}</script><div data-shell-ready><span id="playground.navbar.fixture"></span></div><script>const language=navigator.language.startsWith("de")?"de":"en";document.documentElement.lang=language;document.getElementById("playground.navbar.fixture").textContent=${JSON.stringify(labels)}[language];</script></body></html>`;
  await writeFile(join(folder, "index.html"), html);
}
await writeFile(join(root, ".semio-site.json"), JSON.stringify({version: 1, files: site.editors.map(editor => ({path: editor.variant + "/index.html"}))}));
console.log(root);
