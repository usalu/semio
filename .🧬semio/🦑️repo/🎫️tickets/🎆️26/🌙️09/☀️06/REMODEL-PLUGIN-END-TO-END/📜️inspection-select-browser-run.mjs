import { build, transform } from "esbuild";
import { compile } from "@tailwindcss/node";
import { Scanner } from "@tailwindcss/oxide";
import { readFile, mkdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const ticket = dirname(fileURLToPath(import.meta.url)), dir = join(ticket, "🗑️generated/p"); await mkdir(dir, { recursive: true });
const out = join(dir, "inspection-select.js");
await build({ entryPoints: [join(ticket, "📜️inspection-select-browser.tsx")], outfile: out, bundle: true, platform: "browser", format: "esm", jsx: "automatic", define: { "import.meta.vitest": "undefined" }, external: ["node:*"], plugins: [{ name: "production-test-boundary", setup(builder) { builder.onLoad({ filter: /\.[cm]?[jt]sx?$/ }, async args => { const source = await readFile(args.path, "utf8"); if (!source.includes("import.meta.vitest")) return; const tsx = args.path.endsWith(".tsx"), loader = tsx ? "tsx" : args.path.endsWith(".ts") ? "ts" : "js"; const result = await transform(source, { loader, define: { "import.meta.vitest": "undefined" }, minifySyntax: true, target: "esnext", jsx: "preserve" }); return { contents: result.code, loader: tsx ? "jsx" : "js" }; }); } }], logLevel: "warning" });
const ui = resolve("🧰️framework/🔨️modules/🖱️ui"), cssPath = join(ui, "🧵️styles/🎨️.css"), compiler = await compile(await readFile(cssPath, "utf8"), { base: dirname(cssPath), onDependency: () => {} });
const css = compiler.build(new Scanner({ sources: [{ base: ui, pattern: "**/*.{tsx,ts}", negated: false }] }).scan());
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(process.cwd());
const { chromium, webkit } = await import("@playwright/test");
for (const [browserName, engine] of [["chromium", chromium], ["webkit", webkit]]) {
  const browser = await engine.launch({ headless: true });
  try {
    for (const [locale, input, label, photo, error, views] of [["en", "keyboard", "Point colours", "As photographed", "Reprojection error", "Number of pictures"], ["de", "touch", "Punktfarben", "Wie fotografiert", "Rückprojektionsfehler", "Anzahl Bilder"]]) {
      const page = await browser.newPage({ viewport: { width: 320, height: 480 }, hasTouch: true, isMobile: true }); page.setDefaultTimeout(5000);
      try {
        await page.setContent('<!doctype html><meta name="viewport" content="width=device-width, initial-scale=1"><main id="root" data-shell-id="fixture"></main>');
        await page.addStyleTag({ content: css }); await page.evaluate(locale => { window.inspectionLocale = locale; }, locale); await page.addScriptTag({ path: out, type: "module" });
        const trigger = page.getByRole("combobox", { name: label, exact: true }); await trigger.waitFor({ state: "visible" }); assert.match(await trigger.innerText(), new RegExp(photo));
        const choose = async (choice, expected) => { if (input === "keyboard") { await trigger.focus(); await page.keyboard.press("Enter"); } else await trigger.tap(); const option = page.getByRole("option", { name: choice, exact: true }); await option.waitFor({ state: "visible" }); if (input === "keyboard") { await page.keyboard.press("Home"); for (let i = 0; i < ["photo", "error", "views"].indexOf(expected); i++) await page.keyboard.press("ArrowDown"); await page.keyboard.press("Enter"); } else await option.tap(); await page.waitForFunction(([expected]) => window.inspectionFixture.events().at(-1)?.input === expected, [expected]); assert.match(await trigger.innerText(), new RegExp(choice)); };
        await choose(error, "error"); await choose(views, "views"); await choose(photo, "photo");
        const events = await page.evaluate(() => window.inspectionFixture.events()); assert.deepEqual(events.map(event => event.input), ["error", "views", "photo"]);
        for (const event of events) { assert.equal(event.action, "setInspection"); assert.equal(event.trigger, "change"); assert.deepEqual(event.args, { field: "pointColours" }); }
        assert.equal(await trigger.evaluate(node => document.activeElement === node), true);
        await trigger.focus(); await page.keyboard.press("Enter");
        assert.equal(await page.getByRole("option", { name: photo, exact: true }).getAttribute("aria-selected"), "true");
        await page.keyboard.press("Escape"); await page.waitForFunction(() => document.querySelector('[role="combobox"]')?.getAttribute("aria-expanded") === "false");
        assert.equal(await trigger.evaluate(node => document.activeElement === node), true);
        assert.equal(await page.evaluate(() => window.inspectionFixture.events().length), 3);
        console.log(JSON.stringify({ browser: browserName, locale, input, selected: events.map(event => event.input), action: "setInspection:pointColours", escapePreserved: true, focusReturned: true }));
      } finally { await page.close(); }
    }
  } finally { await browser.close(); }
}
