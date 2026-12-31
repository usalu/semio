// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { build } from "esbuild";
import { expect, it } from "vitest";
import { launchChromium } from "../../../../🧪️tests/🌐️chromium-launch/🟦️.ts";
import { observeFixtureStyles } from "../../../../🧪️tests/🌐️chromium-launch/styles.ts";
import fixture from "./viewport.json";
import activation from "./activation.json";

it("keeps keyboard selection in the visible menu level when the editor shrinks", async () => {
  const base = resolve(import.meta.dirname, "../../../../🧵️styles");
  const theme = await compile(readFileSync(resolve(base, "🎨️.css"), "utf8"), { base, onDependency() {} });
  const bundle = await build({
    bundle: true, write: false, jsx: "automatic", format: "esm", define: { "process.env.NODE_ENV": '"production"' },
    stdin: { resolveDir: import.meta.dirname, loader: "tsx", contents: `
      import { createRoot } from "react-dom/client";
      import { createShellScope, ShellScopeProvider } from "../../../🐚️ShellScope/🟦️.tsx";
      import { createMemoryStoragePort } from "../../../../🔨️modules/🗄️storage-port/🟦️.ts";
      import sample from "./viewport.json";
      import { ContextMenuController } from "../../🟦️.tsx";
      import { uiDataLabel } from "../../../🎗️UiLabel/🟦️.tsx";
      const scope = createShellScope({storage:createMemoryStoragePort(), initialLocale:document.documentElement.lang});
      const { title, label } = sample[Number(document.body.dataset.index)];
      const rows = prefix => Array.from({length: 24}, (_, index) => ({
        id: prefix + index, label: uiDataLabel(label + " " + index),
        onSelect: () => {
          document.body.dataset.selection = prefix + index;
          document.body.dataset.runs = String(Number(document.body.dataset.runs ?? 0) + 1);
        },
      }));
      const items = rows("root");
      items[0].children = rows("child");
      items[0].children[0].children = rows("leaf");
      const root = createRoot(document.querySelector("main"));
      const render = items => root.render(<ShellScopeProvider scope={scope}>
        <ContextMenuController open position={{x:52,y:78}} items={items} title={uiDataLabel(title)} onOpenChange={() => {}} />
      </ShellScopeProvider>);
      render(items);
      document.addEventListener("reorder", () => render([...items].reverse()));
    ` },
  });
  const browser = await launchChromium();
  try {
    for (const [index, {width, height, locale}] of fixture.entries()) {
      const page = await browser.newPage();
      await page.setContent(`<!doctype html><html lang="${locale}"><body class="semio-scope" data-index="${index}"><main></main></body></html>`);
      await page.addScriptTag({ type: "module", content: bundle.outputFiles[0]!.text });
      await page.getByRole("menu").waitFor({ state: "attached", timeout: 5000 });
      const settle = await observeFixtureStyles(page, theme);
      const verify = async (path: string) => {
        await settle();
        const result = await page.evaluate(() => {
          const row = document.activeElement!;
          const { left, right, top, bottom } = row.getBoundingClientRect();
          const hit = (y: number) => row.contains(document.elementFromPoint((left + right) / 2, y));
          return { path: row.getAttribute("data-context-menu-path"), start: hit(top + 2), end: hit(bottom - 2) };
        });
        expect.soft(result, `${width} × ${height} row ${path}`).toEqual({ path, start: true, end: true });
      };
      await settle();
      await page.keyboard.press("ArrowUp");
      await verify("23");
      for (const { key, runs } of activation) {
        await page.evaluate(() => { document.body.dataset.runs = "0"; });
        await page.keyboard.press(key);
        expect.soft(await page.locator("body").getAttribute("data-runs"), key).toBe(String(runs));
      }
      const body = page.locator("body");
      await page.evaluate(() => { document.body.dataset.runs = "0"; });
      await page.keyboard.down("Control");
      await page.keyboard.down("Space");
      await page.keyboard.up("Control");
      await page.keyboard.up("Space");
      expect.soft(await body.getAttribute("data-runs"), "modifier released first").toBe("0");
      await page.locator('[data-context-menu-path="23"]').evaluate(row => (row as HTMLElement).click());
      expect.soft(await body.getAttribute("data-runs"), "assistive activation").toBe("1");
      await page.locator('[data-context-menu-path="23"]').click({ modifiers: ["Shift"] });
      expect.soft(await body.getAttribute("data-runs"), "modified pointer click").toBe("2");
      await page.mouse.move(0, 0);
      await page.setViewportSize({ width, height });
      await verify("23");
      await page.keyboard.press("Home");
      await verify("0");
      await page.keyboard.press("Shift+Enter");
      expect.soft(await page.getByRole("menu").count()).toBe(1);
      await page.keyboard.press("ArrowRight");
      await verify("0.0");
      await page.keyboard.press("Enter");
      await verify("0.0.0");
      await page.keyboard.press("Escape");
      await verify("0.0");
      await page.keyboard.press("ArrowLeft");
      await verify("0");
      await page.keyboard.press("Enter");
      await verify("0.0");
      await page.setViewportSize({ width: 2400, height: 640 });
      await page.keyboard.press("End");
      await verify("0.23");
      const seam = await page.evaluate(() => {
        const parent = document.querySelector('[data-slot="context-menu-content"]')!.getBoundingClientRect();
        const child = document.querySelector('[data-slot="context-menu-submenu"]')!.getBoundingClientRect();
        return child.left - parent.right;
      });
      expect.soft(seam).toBe(0);
      await page.setViewportSize({ width: 2400, height: 240 });
      await settle();
      await page.evaluate(() => {
        document.querySelector<HTMLElement>('[data-slot="context-menu-primary"]')!.style.overflowAnchor = "none";
        document.dispatchEvent(new Event("reorder"));
      });
      await page.locator('[data-context-menu-path="23.23"]').waitFor({ state: "attached", timeout: 5000 });
      await verify("23.23");
      expect.soft(await page.evaluate(() => {
        const row = document.querySelector('[data-context-menu-path="23"]')!;
        const { left, right, top, bottom } = row.getBoundingClientRect();
        return row.contains(document.elementFromPoint((left + right) / 2, (top + bottom) / 2));
      })).toBe(true);
      await page.setViewportSize({ width, height });
      await verify("23.23");
      await page.keyboard.press("Enter");
      expect.soft(await page.locator("body").getAttribute("data-selection")).toBe("child23");
      const adjacent = page.locator('[data-context-menu-path="23.22"]');
      await adjacent.hover({ timeout: 3000 });
      await verify("23.22");
      await adjacent.click({ timeout: 3000 });
      expect.soft(await body.getAttribute("data-selection")).toBe("child22");
      await page.close();
    }
  } finally {
    await browser.close();
  }
}, 45_000);
