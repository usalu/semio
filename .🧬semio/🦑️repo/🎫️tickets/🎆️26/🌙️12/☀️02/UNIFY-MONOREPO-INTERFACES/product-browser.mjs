import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import path from "node:path";
import { readFile } from "node:fs/promises";
import { build } from "esbuild";
import { compile } from "@tailwindcss/node";
import { Scanner } from "@tailwindcss/oxide";
import { chromium } from "playwright";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const ui = path.resolve("🧰️framework/🔨️modules/🖱️ui");
const element = name => path.join(ui, "🧱️elements", name, "🟦️.tsx");
const entries = [
  ["CatalogIcon as Icon", element("🔣️Icons")],
  ["OverviewCard", element("🃏️OverviewCard")],
  ["useLabel, useLabelFormatter", element("🏷️Label")],
  ["cn", path.join(ui, "🔨️modules/🏷️class-name-composition/🟦️.ts")],
  ["initUiLocaleSync, readStoredUiChromeLocale, registerUiTranslationBundles", path.join(ui, "🌐️i18n/🟦️.ts")],
];
const bundle = await build({
  logLevel: "silent", entryPoints: [path.join(ticket, "product-cards.tsx")], bundle: true, minify: false, write: false, jsx: "automatic",
  format: "iife", define: { "process.env.NODE_ENV": '"production"', "import.meta.env": "{}", "import.meta.vitest": "undefined" },
  plugins: [{ name: "ui-components", setup(builder) {
    builder.onResolve({ filter: /📦️packages\/🟦️typescript\/🟦️\.ts$/ }, args => {
      if (path.resolve(args.resolveDir,args.path) === path.resolve("🧰️framework/📦️packages/🟦️typescript/🟦️.ts")) return { path: "framework", namespace: "test-framework" };
    });
    builder.onResolve({ filter: /^@semio-tech\/framework$/ }, () => ({ path: "framework", namespace: "test-framework" }));
    builder.onLoad({ filter: /.*/, namespace: "test-framework" }, () => ({
      contents: [
        path.join(ui, "🔨️modules/🗄️storage-port/🟦️.ts"),
        path.join(ui, "🔨️modules/🆔️element-identity/🟦️.ts"),
        path.resolve("🧰️framework/🔨️modules/🛂️manifest/🏷️ui-contract-and-canvas-types/🟦️.ts"),
      ].map(source => `export * from ${JSON.stringify(source)};`).join("\n"), resolveDir: ui,
    }));
    builder.onResolve({ filter: /^@semio-tech\/ui-react$/ }, () => ({ path: "components", namespace: "test" }));
    builder.onLoad({ filter: /.*/, namespace: "test" }, () => ({
      contents: entries.map(([names, source]) => `export { ${names} } from ${JSON.stringify(source)};`).join("\n"),
      resolveDir: ui,
    }));
  }}],
}).catch(error => { throw new Error([...new Set(error.errors.map(item => item.location?.file + " " + item.text))].slice(0,8).join("\n")); });
const cssFile = path.join(ui, "🎨️styling/🖌️ui/🎨️.css");
const compiler = await compile(await readFile(cssFile, "utf8"), { base: path.dirname(cssFile), onDependency() {} });
const sources = [element("🃏️OverviewCard"), element("🗂️WindowChrome"), path.resolve("🏢️semio-tech/🎡️play/⚛️play-card.tsx"), path.resolve("♻️mit-bestand/🧺️demonstrator/⚛️demonstrator-card.tsx"), path.join(ticket,"product-cards.tsx")];
const css = compiler.build(new Scanner({ sources: [] }).scanFiles(await Promise.all(sources.map(async file => ({ content: await readFile(file, "utf8"), extension: "tsx" })))));
const browser = await chromium.launch({ channel: "chrome" });
try {
  for (const [width, height, locale] of [[320,568,"de"], [844,390,"en"], [820,1180,"de"], [1440,900,"en"]]) {
    const page = await browser.newPage({ viewport: { width, height }, locale });
    page.on("response", response => { if (response.status() >= 400) console.error(response.status(), response.url()); });
    page.on("pageerror", error => console.error(error));
    await page.setContent(`<!doctype html><html lang="${locale}"><meta name="viewport" content="width=device-width, initial-scale=1"><div id="cards"></div></html>`);
    await page.addStyleTag({ content: css });
    await page.addScriptTag({ content: bundle.outputFiles[0].text });
    const cards = page.locator("button[data-overview-card][data-layered-zoom]");
    await cards.first().waitFor({ timeout: 60000 });
    assert.equal(await cards.count(), 2);
    for (const card of await cards.all()) {
      assert.match(await card.getAttribute("aria-label"), locale === "de" ? /öffnen/u : /^Open /u);
      assert.equal(await card.locator("button,[data-slot$='-open-chip']").count(), 0);
      await card.focus();
      await card.press("Enter");
      assert.equal(await page.locator("body").getAttribute("data-opened"), "true");
      await page.locator("body").evaluate(body => body.removeAttribute("data-opened"));
    }
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    console.log(`${width} × ${height} ${locale} passed`);
    await page.close();
  }
} finally {
  await browser.close();
}
