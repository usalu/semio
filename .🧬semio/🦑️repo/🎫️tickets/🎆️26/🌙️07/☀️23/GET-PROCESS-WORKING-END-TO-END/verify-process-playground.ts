import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { loadPlaywrightV1 } = await import(pathToFileURL(resolve(
  "🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts",
)).href);
const { chromium } = await loadPlaywrightV1(process.cwd());
if (!existsSync(chromium.executablePath())) throw Error("The repo-managed Chromium is missing");
if (process.argv[2] === "--preflight") {
  console.log(chromium.executablePath());
  process.exit(0);
}

const origin = new URL(process.argv[2] ?? "");
if (origin.protocol !== "http:" || !["127.0.0.1", "localhost", "[::1]"].includes(origin.hostname)) {
  throw Error("Supply the local origin reported by the owned Process3D playground");
}

const browser = await chromium.launch({ executablePath: chromium.executablePath(), headless: true });
const languages = [
  { locale: "en-US", example: "Drilled Plate", alternate: "Demo" },
  { locale: "de-DE", example: "Gebohrte Platte", alternate: "Demo" },
] as const;
try {
  for (const { locale, example, alternate } of languages) {
    const context = await browser.newContext({ locale, viewport: { width: 1440, height: 1000 } });
    try {
      const page = await context.newPage();
      const pageErrors: string[] = [];
      page.on("pageerror", error => pageErrors.push(error.message));
      await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 120_000 });
      const canvas = page.locator("canvas:visible").first();
      await canvas.waitFor({ timeout: 180_000 });
      const combo = page.locator('[id="playground.navbar.fixture"][role="combobox"]');
      await combo.waitFor({ timeout: 180_000 });
      const originalLabel = (await combo.innerText()).trim();
      const desired = originalLabel === example ? alternate : example;
      const artifact = page.locator('[id="framework.panel.artifact"]');
      const tree = page.locator('[data-tree-window-key="process3d-play-document.tree"]:visible');
      if (!(await tree.isVisible())) await artifact.click();
      await tree.waitFor({ timeout: 60_000 });
      const rows = tree.locator('[role="treeitem"][id]');
      await rows.first().waitFor({ timeout: 60_000 });
      const state = () => rows.evaluateAll(items => items.map(item => item.id));
      const before = await state();
      if (before.length === 0) throw Error(`${locale}: initial Process tree has no stock row`);
      await combo.click();
      await page.getByRole("option", { name: desired, exact: true }).click();
      await combo.filter({ hasText: desired }).waitFor({ timeout: 90_000 });
      await page.waitForFunction(previous => {
        const windows = [...document.querySelectorAll('[data-tree-window-key="process3d-play-document.tree"]')];
        const tree = windows.find(window => window.getClientRects().length > 0);
        const rows = [...(tree?.querySelectorAll('[role="treeitem"][id]') ?? [])].map(item => item.id);
        return rows.length > 0 && JSON.stringify(rows) !== JSON.stringify(previous);
      }, before, { timeout: 90_000 });
      await canvas.waitFor();
      if (pageErrors.length) throw Error(pageErrors.join("\n"));
      console.log(JSON.stringify({ locale, originalLabel, selected: desired, before, after: await state() }));
    } finally {
      await context.close();
    }
  }
} finally {
  await browser.close();
}
