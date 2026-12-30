/** 🎹 Exercises native keyboard and pointer behavior in the live menu and palette components. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import type { Locator, Page } from "playwright";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { launchManagedBrowser } from "./xlsx-managed-browser.ts";
import vectors from "./menu-keyboard-vectors.json";

process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(process.cwd());
const osPackage = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json");
const browsers = createRequire(osPackage)("playwright") as typeof import("playwright");
const bundle = await Bun.build({
  entrypoints: [join(import.meta.dir, "menu-keyboard.surface.tsx")],
  target: "browser",
  format: "esm",
  external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"],
});
const entry = bundle.outputs.find(output => output.kind === "entry-point");
assert(bundle.success && entry, bundle.logs.join("\n"));
const source = await entry.text();
const origin = "http://keyboard.test";

async function checkActivation(page: Page, action: Locator, name: string) {
  await action.waitFor({ timeout: 10_000 });
  const root = page.locator("#control-root");
  await root.evaluate(node => {
    window.addEventListener("keydown", event => {
      if (event.key === "Enter" || event.key === " ") node.dataset.handled = String(event.defaultPrevented);
    });
    window.addEventListener("keyup", event => {
      if (event.key === " ") node.dataset.releaseHandled = String(event.defaultPrevented);
    });
  });
  const selectionCount = async () => Number(await root.getAttribute("data-selected"));
  for (const { key, selected, handled } of vectors) {
    await action.focus();
    const before = await selectionCount();
    await page.keyboard.press(key);
    assert.equal(await selectionCount() - before, selected, `${name} ${key}: activation count`);
    assert.equal(await root.getAttribute("data-handled"), String(handled), `${name} ${key}: key ownership`);
    if (key.endsWith("Space")) {
      assert.equal(await root.getAttribute("data-release-handled"), String(handled), `${name} ${key}: release ownership`);
    }
  }
  const before = await selectionCount();
  const center = () => action.evaluate(node => {
    const bounds = node.getBoundingClientRect();
    const x = (Math.max(0, bounds.left) + Math.min(innerWidth, bounds.right)) / 2;
    const y = (Math.max(0, bounds.top) + Math.min(innerHeight, bounds.bottom)) / 2;
    return { x, y, hit: node.contains(document.elementFromPoint(x, y)), bounds: bounds.toJSON() };
  });
  const hover = await center();
  await page.mouse.move(hover.x, hover.y);
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  const point = await center();
  assert(point.hit, `${name}: no visible pointer target ${JSON.stringify(point.bounds)}`);
  await root.evaluate(node => {
    node.dataset.pointerEvents = "";
    for (const type of ["pointerdown", "pointerup", "click"]) {
      document.addEventListener(type, event => {
        if (!(event instanceof MouseEvent) || !(event.target instanceof Element)) return;
        const target = event.target.closest("[id]")?.id ?? event.target.nodeName;
        node.dataset.pointerEvents += `${type}@${event.clientX},${event.clientY}:${target} `;
      }, true);
    }
  });
  await page.mouse.click(point.x, point.y);
  assert.equal(await selectionCount() - before, 1,
    `${name}: pointer activation at ${JSON.stringify(point)} ${await root.getAttribute("data-pointer-events")}`);
  await action.dispatchEvent("click");
  assert.equal(await selectionCount() - before, 2, `${name}: assistive activation`);
}

const failures: unknown[] = [];
for (const engine of ["chromium", "firefox", "webkit"] as const) {
  const browser = await launchManagedBrowser(browsers[engine], { timeout: 20_000 });
  try {
    const page = await browser.newPage();
    page.on("pageerror", error => console.error(`${engine}: ${error.message}`));
    for (const control of ["menu", "palette"]) {
      await page.route(`${origin}/${control}`, route => route.fulfill({ contentType: "text/html", body: `
        <style>
          :root { --chip-row-height: 24px; }
          body { margin: 0; overflow: hidden; }
          .w-max { width: max-content; }
          [role="menuitem"] { display: flex; align-items: center; }
          [data-context-menu-scroll] { width: 200px; overflow: auto; }
          [data-keyboard-control="palette"] { width: 200px; margin: 24px; }
          .pointer-events-auto { pointer-events: auto; }
          svg { width: 16px; height: 16px; }
        </style>
        <div id="control-root" data-keyboard-control="${control}"></div>
        <script type="module" src="/keys.js"></script>` }));
    }
    await page.route(`${origin}/keys.js`, route => route.fulfill({ contentType: "text/javascript", body: source }));
    await page.goto(`${origin}/menu`);
    await checkActivation(page, page.getByRole("menuitem", { name: "Insert" }), `${engine} menu`);
    const submenu = page.getByRole("menuitem", { name: "Format" });
    await submenu.focus();
    await page.keyboard.press("Control+Enter");
    assert.equal(await submenu.getAttribute("aria-expanded"), "false", `${engine}: modified submenu key`);
    await page.keyboard.press("Enter");
    assert.equal(await submenu.getAttribute("aria-expanded"), "true", `${engine}: plain submenu key`);
    await page.getByRole("menuitem", { name: "Number" }).waitFor({ timeout: 10_000 });
    await page.goto(`${origin}/palette`);
    await checkActivation(page, page.getByRole("button", { name: "Text block" }), `${engine} palette`);
    console.log(`${engine} ${browser.version()} passed menu and palette key cases, pointer and assistive activation, and submenu navigation`);
  } catch (error) {
    console.error(`${engine}: ${String(error)}`);
    failures.push(error);
  } finally {
    await browser.close();
  }
}
if (failures.length) throw new AggregateError(failures, "Keyboard behavior differed from the neutral vectors");
