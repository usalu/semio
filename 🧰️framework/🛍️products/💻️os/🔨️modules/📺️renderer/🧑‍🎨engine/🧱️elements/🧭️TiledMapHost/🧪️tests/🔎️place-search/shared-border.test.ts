// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { build } from "esbuild";
import { expect, it } from "vitest";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { observeFixtureStyles } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/styles.ts";
import fixture from "./shared-border.json";

it("uses one shared seam between document and online place results", async () => {
  const base = resolve(import.meta.dirname, "../../../../../../../../../🔨️modules/🖱️ui/🧵️styles");
  const theme = await compile(readFileSync(resolve(base, "🎨️.css"), "utf8"), { base, onDependency() {} });
  const bundle = await build({
    bundle: true, write: false, loader: { ".css": "empty" }, jsx: "automatic", format: "esm", define: { "process.env.NODE_ENV": '"production"' },
    plugins: [{ name: "focused-ui", setup(build) {
      build.onResolve({ filter: /^@semio-tech\/ui-react$/ }, () => ({ path: "ui", namespace: "fixture" }));
      build.onLoad({ filter: /.*/, namespace: "fixture" }, () => ({ resolveDir: import.meta.dirname, loader: "ts", contents: `
        export { SharedBorderRow } from "../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx";
        export { useLabel, useUiTranslation } from "../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🏷️Label/🟦️.tsx";
        export { UiI18nProvider } from "../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/📚️I18n/⚛️context/🟦️.ts";
        export { createShellI18nInstance } from "../../../../../../../../../🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
      ` }));
    }}],
    stdin: { resolveDir: import.meta.dirname, loader: "tsx", contents: `
      import { createRoot } from "react-dom/client";
      import { createShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
      import { MapPlaceFinder } from "../../🔍️place-finder/🟦️.tsx";
      import fixture from "../🧫️fixtures/🔎️place-search/🔣️.json";
      const places = fixture.places.map(place => ({ ...place, kind: "position" }));
      createRoot(document.querySelector("main")).render(<UiI18nProvider instance={createShellI18nInstance(document.documentElement.lang)}>
        <MapPlaceFinder places={places} onPick={() => {}} onLocate={() => {}} geocoder={{service:"test", search: async query => { document.body.dataset.searched = query; return { places: [] }; }}} />
      </UiI18nProvider>);
    ` },
  });
  const browser = await launchChromium();
  try {
    for (const locale of ["en", "de"]) {
      const page = await browser.newPage();
      const errors: string[] = [];
      page.on("pageerror", error => errors.push(error.message));
      await page.setContent(`<!doctype html><html lang="${locale}"><body class="semio-scope"><main></main></body></html>`);
      await page.addScriptTag({ type: "module", content: bundle.outputFiles[0]!.text });
      const input = page.getByRole("combobox");
      await input.fill(fixture.query, { timeout: 5000 }).catch(error => { throw new Error(`${error.message}; page errors: ${errors.join("; ")}`); });
      const settle = await observeFixtureStyles(page, theme);
      await settle();
      const result = await page.evaluate(() => {
        const local = [...document.querySelectorAll('[data-map-place-entry="own"]')];
        const online = document.querySelector('[data-map-place-entry="online"]')!;
        const previous = local.at(-1)!;
        return {
          localCount: local.length,
          seam: online.getBoundingClientRect().top - previous.getBoundingClientRect().bottom,
          border: parseFloat(getComputedStyle(online).borderTopWidth),
        };
      });
      expect(result).toEqual({ localCount: fixture.localCount, seam: fixture.seam, border: fixture.border });
      await page.locator('[data-map-place-entry="online"]').click();
      expect(await page.locator("body").getAttribute("data-searched")).toBe(fixture.query);
      expect(errors).toEqual([]);
      await page.close();
    }
  } finally { await browser.close(); }
}, 30000);
