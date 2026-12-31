// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { build } from "esbuild";
import { expect, it } from "vitest";
import { launchChromium } from "../../../../🧪️tests/🌐️chromium-launch/🟦️.ts";
import { observeFixtureStyles } from "../../../../🧪️tests/🌐️chromium-launch/styles.ts";
import fixture from "./mobile-overflow.json";

it("keeps every mobile panel tab reachable across resize and keyboard selection", async () => {
  const base = resolve(import.meta.dirname, "../../../../🧵️styles");
  const theme = await compile(readFileSync(resolve(base, "🎨️.css"), "utf8"), { base, onDependency() {} });
  const bundle = await build({
    bundle: true, write: false, jsx: "automatic", format: "esm", define: { "process.env.NODE_ENV": '"production"' },
    stdin: { resolveDir: import.meta.dirname, loader: "tsx", contents: `
      import { createRoot } from "react-dom/client";
      import { Layout } from "../../🟦️.tsx";
      import { Icon } from "../../../🔣️Icons/🟦️.tsx";
      import { createShellScope, ShellScopeProvider } from "../../../🐚️ShellScope/🟦️.tsx";
      import { createMemoryStoragePort } from "../../../../🔨️modules/🗄️storage-port/🟦️.ts";
      import sample from "./mobile-overflow.json";
      const locale = document.documentElement.lang;
      const scope = createShellScope({storage:createMemoryStoragePort(), initialLocale:locale});
      scope.rootRef.current = document.body;
      const icon = () => <Icon icon="layers" size="small" />;
      const explicitSelection = document.body.dataset.explicit === "true";
      const tabs = sample.labels[locale].map((name,i) => ({id:"root"+i,name,icon,kind:"branch", children:
        sample.labels[locale].map((label,j) => ({id:"item"+i+"-"+j, name:label, kind:"leaf",icon,trees:[],explicitSelection}))}));
      createRoot(document.querySelector("main")).render(<ShellScopeProvider scope={scope}>
        <Layout mobile canvas={<div/>} mobilePanel={{visible:true,tabs}} />
      </ShellScopeProvider>);
    ` },
  });
  const browser = await launchChromium();
  try {
    for (const [locale, labels] of Object.entries(fixture.labels)) {
      const page = await browser.newPage({ hasTouch: true, viewport: { width: fixture.sizes[0]!, height: fixture.height } });
      await page.setContent(`<!doctype html><html lang="${locale}"><body class="semio-scope touch"><main style="position:fixed;inset:0"></main></body></html>`);
      await page.addScriptTag({ type: "module", content: bundle.outputFiles[0]!.text });
      const rows = page.locator('[data-slot="mobile-panel-tabs"]');
      await rows.last().waitFor({ state: "attached", timeout: 5000 });
      const settle = await observeFixtureStyles(page, theme);
      await settle();
      expect(await rows.count()).toBe(2);
      const buttons = rows.last().getByRole("tab");
      await buttons.first().focus();
      await page.keyboard.press("End");
      for (const width of fixture.sizes) {
        await page.setViewportSize({ width, height: fixture.height });
        await settle();
        const result = await page.evaluate(() => {
          const rows = [...document.querySelectorAll('[data-slot="mobile-panel-tabs"]')];
          const target = document.activeElement!;
          const rect = target.getBoundingClientRect();
          const hit = (x: number) => target.contains(document.elementFromPoint(x, rect.top + rect.height / 2));
          const areas = [...rows, document.querySelector('[data-slot="mobile-panel-content"]')!].map(el => el.getBoundingClientRect());
          return {
            focus: target.getAttribute("data-tab-id"),
            selected: target.getAttribute("aria-selected"),
            ends: [hit(rect.left + 2), hit(rect.right - 2)],
            seams: areas.slice(1).map((area, i) => area.top - areas[i]!.bottom),
            width: document.documentElement.scrollWidth,
          };
        });
        expect.soft(result, locale + " " + width).toEqual({ focus: "item0-" + (labels.length - 1), selected: "true", ends: [true, true], seams: [fixture.seam, fixture.seam], width });
      }
      await page.keyboard.press("Home");
      await settle();
      expect(await buttons.first().getAttribute("aria-selected")).toBe("true");
      await page.setViewportSize({ width: Math.min(...fixture.sizes), height: fixture.height });
      await settle();
      const outerOffset = await rows.first().evaluate(row => row.scrollLeft);
      for (const [index, label] of labels.entries()) {
        if (index > 0) await page.keyboard.press("ArrowRight");
        await settle();
        const active = rows.last().getByRole("tab", { selected: true, name: label, exact: true });
        expect(await active.count(), locale + " " + label).toBe(1);
        expect.soft(await active.evaluate(button => {
          const box = button.getBoundingClientRect();
          return button === document.activeElement && [box.left + 2, box.right - 2].every(x => button.contains(document.elementFromPoint(x, box.top + box.height / 2)));
        }), label).toBe(true);
        expect(await rows.first().evaluate(row => row.scrollLeft)).toBe(outerOffset);
      }
      const rootFrame = page.locator('[data-slot="mobile-panel-tab-frame"]').first();
      const next = rootFrame.locator('[data-side="forward"]');
      expect(await next.getAttribute("aria-label")).toBeTruthy();
      const sizes = await page.locator('[data-slot="mobile-panel-tab-button"],[data-slot="tab-row-arrow"]').evaluateAll(controls =>
        controls.map(el => Math.min(el.getBoundingClientRect().width, el.getBoundingClientRect().height)));
      expect.soft(Math.min(...sizes), locale).toBeGreaterThanOrEqual(fixture.touchMinimum);
      await page.emulateMedia({ reducedMotion: "reduce" });
      for (const side of ["forward", "back"]) {
        const arrow = rootFrame.locator(`[data-side="${side}"]`);
        const row = rows.first();
        const edge = side === "forward" ? row.locator("button[data-tab-id]").last() : row.locator("button[data-tab-id]").first();
        let offset = await row.evaluate(el => el.scrollLeft);
        for (let step = 0; step < labels.length * 2 && await arrow.count(); step++) {
          await arrow.tap({ timeout: 2500 });
          await settle();
          const current = await row.evaluate(el => el.scrollLeft);
          const delta = (current - offset) * (side === "forward" ? 1 : -1);
          expect(delta).toBeGreaterThan(0);
          expect(delta).toBeLessThanOrEqual(Math.min(...fixture.sizes) - 2 * fixture.touchMinimum);
          offset = current;
        }
        expect(await arrow.count()).toBe(0);
        expect(await edge.evaluate(el => el === document.activeElement, undefined, { timeout: 1500 })).toBe(true);
      }
      for (const [index, label] of labels.entries()) {
        if (index > 0) await page.keyboard.press("Tab");
        await settle();
        const root = rows.first().locator("button[data-tab-id]").nth(index);
        expect.soft(await root.evaluate(button => {
          const box = button.getBoundingClientRect();
          return button === document.activeElement && [box.left + 2, box.right - 2].every(x => button.contains(document.elementFromPoint(x, box.top + box.height / 2)));
        }), label).toBe(true);
      }
      const previous = rootFrame.locator('[data-side="back"]');
      for (const arrow of [previous, next]) {
        await arrow.focus({ timeout: 1500 });
        for (let step = 0; step < labels.length * 2 && await arrow.count(); step++) {
          await page.keyboard.press("Enter");
          await settle();
        }
        expect(await arrow.count()).toBe(0);
        const remaining = await rows.first().evaluate((row, back) => back ? row.scrollLeft : row.scrollWidth - row.clientWidth - row.scrollLeft, arrow === previous);
        expect(remaining).toBe(0);
      }
      await page.setContent(`<!doctype html><html lang="${locale}"><body data-explicit="true" class="semio-scope touch"><main style="position:fixed;inset:0"></main></body></html>`);
      await page.addScriptTag({ type: "module", content: bundle.outputFiles[0]!.text });
      await rows.last().waitFor({ state: "attached", timeout: 5000 });
      const settleFolded = await observeFixtureStyles(page, theme);
      await settleFolded();
      const sheet = page.locator('[data-panel="mobilePanel"]');
      const scrollBody = page.locator('[data-slot="mobile-panel-content"]');
      const foldedHeight = (await sheet.boundingBox())!.height;
      const tabBottom = await rows.last().evaluate(row => row.getBoundingClientRect().bottom);
      expect(foldedHeight, locale).toBeLessThan(fixture.height / 3);
      expect((await sheet.boundingBox())!.y + foldedHeight - tabBottom, locale).toBe(fixture.seam);
      expect(await scrollBody.count()).toBe(0);
      const explicitTab = rows.last().getByRole("tab").first();
      await explicitTab.focus();
      await page.keyboard.press("Enter");
      await settleFolded();
      expect(await scrollBody.count()).toBe(1);
      expect((await sheet.boundingBox())!.height, locale).toBeGreaterThan(foldedHeight * 2);
      expect(await explicitTab.evaluate(tab => document.activeElement === tab), locale).toBe(true);
      await page.close();
    }
  } finally {
    await browser.close();
  }
}, 30000);
