/** 🚦️ Checks that an invalid prepared catalog is published as a Layout boot failure. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { createContext, SourceTextModule, SyntheticModule } from "node:vm";
import { JSDOM } from "jsdom";
import ts from "typescript";

const [root = process.cwd()] = process.argv.slice(2);
const fromRepo = path => pathToFileURL(join(process.cwd(), path)).href;
const { preparedAppBootCatalogV1 } = await import(fromRepo("✏️s/🧑‍💻dev/🧩️catalog/🎮️session/🟦️.ts"));
const { registerBootReadinessV1 } = await import(fromRepo("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚀️entry/📣️readiness/🟦️.ts"));
const source = await readFile(join(root, "✏️s/🧑‍💻dev/🎭️variants/📏️layout/🚀️entry/🟦️.ts"), "utf8");
const { outputText } = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });
const browser = new JSDOM("", { url: "https://layout.semio-tech.com/?example=blank" });
const { window } = browser;
const errors = [];
const context = createContext({
  window, document: window.document, AbortController, CustomEvent: window.CustomEvent, performance,
  console: { error: value => errors.push(String(value)) },
});
const entry = new SourceTextModule(outputText, { context, initializeImportMeta: meta => { meta.env = { VITE_SEMIO_PLUGIN: "layout" }; } });
const dependency = specifier => {
  if (specifier.includes("format-catalog")) return { S_FORMAT_CATALOG_V1: {} };
  if (specifier === "virtual:semio-playground-session") return { PLAYGROUND_SESSION: undefined };
  if (specifier.startsWith("virtual:semio-playground-")) return { default: [] };
  if (specifier.includes("🎮️session")) return { preparedAppBootCatalogV1 };
  if (specifier === "@semio-tech/framework-os-dev") return { bootFrameworkOsDev: () => assert.fail("Invalid catalog reached the mounted framework") };
  if (specifier.includes("readiness")) return { registerBootReadinessV1 };
  if (specifier.includes("usable")) return { whenUsable: () => assert.fail("Invalid catalog entered usable state") };
  throw Error(`Unexpected boot dependency ${specifier}`);
};
try {
  await entry.link(specifier => {
    const exports = dependency(specifier);
    return new SyntheticModule(Object.keys(exports), function () {
      for (const [name, value] of Object.entries(exports)) this.setExport(name, value);
    }, { context });
  });
  await entry.evaluate();
  await assert.rejects(window.semioBootReadyV1, /Prepared browser session required/u);
  const html = window.document.documentElement;
  assert.equal(html.dataset.semioOsError, "layout");
  assert.match(html.dataset.semioOsErrorDetail, /Prepared browser session required/u);
  assert.equal(errors.length, 1);
  console.log("The Layout entry registered and reported the exact prepared-session boot rejection");
} finally {
  window.close();
}
