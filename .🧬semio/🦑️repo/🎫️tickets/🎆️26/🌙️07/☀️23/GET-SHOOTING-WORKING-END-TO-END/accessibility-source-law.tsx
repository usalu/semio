import { strict as assert } from "node:assert";
import { createRequire } from "node:module";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import type { AxeResults } from "axe-core";
import { chromium } from "playwright";
import { renderToStaticMarkup } from "react-dom/server";
import { uiI18n } from "@semio-tech/ui-react";
import { DrawingSheetView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🔍️sheet-view/🟦️.tsx";
import { ShellLanguageSwitchV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️LanguageSwitch/🟦️.tsx";
import { CurrentDocumentNameV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-documents/🟦️.tsx";

const [site] = process.argv.slice(2);
assert(site, "Pass the Pages package directory as the style source");
const assets = join(site, "assets");
const css = await Promise.all((await readdir(assets)).filter(name => name.endsWith(".css")).map(name => readFile(join(assets, name), "utf8")));
const axe = createRequire(import.meta.url).resolve("axe-core/axe.min.js");
const browser = await chromium.launch({ executablePath: process.env.CHROME_PATH, headless: true });
try {
  for (const locale of ["en", "de"] as const) {
    await uiI18n.changeLanguage(locale);
    for (const mobile of [false, true]) {
      const page = await browser.newPage({ viewport: mobile ? { width: 390, height: 844 } : { width: 1440, height: 900 }, isMobile: mobile, hasTouch: mobile });
      try {
        const name = locale === "en" ? "Untitled" : "Unbenannt";
        await page.setContent(`<!doctype html><html lang="${locale}"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Controls fixture</title>${renderToStaticMarkup(
          <main>
            <header style={{ height: 29, display: "flex" }}>
              <ShellLanguageSwitchV1 locale={locale} mobile={mobile} locked={false} onChange={() => {}} />
              <CurrentDocumentNameV1 name={name} locale={locale} onRename={() => {}} />
            </header>
            <DrawingSheetView sheet={{ width: 800, height: 400 }} sheetKey="fixture" color="#ffffff">{() => <span />}</DrawingSheetView>
          </main>,
        )}</html>`);
        for (const content of css) await page.addStyleTag({ content });
        await page.addScriptTag({ path: axe });
        const buttons = await page.getByRole("button").evaluateAll(elements => elements.map(element => {
          const box = element.getBoundingClientRect();
          return { text: element.textContent?.trim(), label: element.getAttribute("aria-label"), width: box.width, height: box.height };
        }));
        assert.equal(buttons.length, 7);
        for (const button of buttons) assert(button.width >= 24 && button.height >= 24, JSON.stringify(button));
        for (const visible of ["EN", "DE", name, "100 %"]) {
          assert(buttons.some(button => button.text === visible && button.label?.startsWith(visible)), `Visible label ${visible} must start the accessible name`);
        }
        const scan = await page.evaluate(async (): Promise<AxeResults> => {
          const engine = (window as Window & { axe?: typeof import("axe-core") }).axe;
          if (!engine) throw new Error("Accessibility engine failed to load");
          return engine.run(document, { runOnly: { type: "rule", values: ["label-content-name-mismatch", "target-size"] } });
        });
        assert.deepEqual(scan.violations.map(rule => [rule.id, rule.nodes.map(node => node.html)]), []);
        console.log(JSON.stringify({ locale, mobile, controls: buttons.length, violations: scan.violations.length }));
      } finally {
        await page.close();
      }
    }
  }
} finally {
  await browser.close();
}
