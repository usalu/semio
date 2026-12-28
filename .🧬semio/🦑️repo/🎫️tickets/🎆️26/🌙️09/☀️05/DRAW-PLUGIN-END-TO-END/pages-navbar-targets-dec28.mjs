import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium } from "playwright";

const [origin, locale = "en", channel = "chrome"] = process.argv.slice(2);
const compare = process.argv.includes("--compare");
const diagnose = process.argv.includes("--diagnose");
const fit = process.argv.includes("--fit");
const exercise = process.argv.includes("--exercise");
const fixture = JSON.parse(await readFile(new URL("pages-navbar-targets-dec28.json", import.meta.url), "utf8"));
const browser = await chromium.launch({ channel, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
try {
  const page = await browser.newPage({ locale, viewport: { width: fixture.widths.at(-1), height: 844 }, isMobile: true, hasTouch: true });
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady === "draw" || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
  const failure = await page.evaluate(() => document.documentElement.dataset.semioOsError ? document.body.innerText.trim().slice(0, 500) : null);
  assert.equal(failure, null, failure ?? undefined);
  await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 30000 });
  const targets = page.locator(fixture.targets);
  await targets.first().waitFor();
  if (process.argv.includes("--save-state")) {
    const saved = page.locator(fixture.saveState.selector);
    await saved.first().waitFor({ state: "attached" });
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    assert.equal(await saved.count(), fixture.saveState.count, "The browser library should announce its saved status through a single element");
  }

  if (fit) await page.addStyleTag({ content: '[data-slot="navbar-item"]:has([id^="playground.navbar.roles."]) { flex-shrink: 0 !important; } [data-slot="navbar-item"]:has([id^="playground.navbar.roles."]) [data-slot="app-name"] { display: none !important; }' });
  if (process.argv.includes("--compact")) await page.addStyleTag({ content: '[id="ui.mobilePanel.toggle"] { min-width: 44px; min-height: 44px; } [id="ui.mobilePanel.toggle"] [data-slot="inline-label"] { position: absolute !important; width: 1px; height: 1px; overflow: hidden; clip: rect(0,0,0,0); white-space: nowrap; } [id="ui.mobilePanel.toggle"] [data-slot="control-hotkey"] { display: none; }' });
  const measure = async () => {
    const scrollWidth = await page.evaluate(() => document.documentElement.scrollWidth);
    const buttons = await targets.evaluateAll(nodes => nodes.map(node => {
      const { width, height, left, right, top, bottom } = node.getBoundingClientRect();
      const hit = document.elementFromPoint((left + right) / 2, (top + bottom) / 2);
      return { label: node.getAttribute("aria-label") ?? node.id, width, height, left, right, hit: node.contains(hit) };
    }));
    return { scrollWidth, buttons };
  };
  for (const width of fixture.widths) {
    await page.setViewportSize({ width, height: 844 });
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    const measured = await measure();
    if (diagnose) {
      await page.waitForTimeout(500);
      const flow = await page.evaluate(() => {
        const first = document.querySelector('[data-slot="navbar-item"]:has([id^="playground.navbar.roles."])');
        return [...first.parentElement.children].map(node => {
          const box = node.getBoundingClientRect();
          const style = getComputedStyle(node);
          return { slot: node.getAttribute("data-slot"), id: node.id, label: node.textContent?.slice(0, 130), x: box.x, width: box.width, classes: node.getAttribute("class"), min: style.minWidth, shrink: style.flexShrink, brand: node.querySelector('[data-slot="app-name"]')?.getBoundingClientRect().width };
        });
      });
      console.log(JSON.stringify({ width, measured: await measure(), flow, parents: await targets.evaluateAll(nodes => nodes.map(node => {
        const describe = element => {
          const box = element.getBoundingClientRect();
          const style = getComputedStyle(element);
          return { id: element.id, slot: element.getAttribute("data-slot"), classes: element.getAttribute("class"), bounds: [box.left, box.top, box.width, box.height], display: style.display, position: style.position, overflow: style.overflow, children: element.childElementCount };
        };
        const lineage = [];
        for (let parent = node; parent && lineage.length < 6; parent = parent.parentElement) lineage.push(describe(parent));
        const box = node.getBoundingClientRect(), hit = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2);
        return { lineage, hit: hit && describe(hit.closest("button") ?? hit) };
      })) }));
      continue;
    }
    if (compare) {
      const style = await page.addStyleTag({ content: `${fixture.targets} { min-inline-size: ${fixture.minimum}px !important; }` });
      const proposed = await measure();
      await style.evaluate(node => node.remove());
      console.log(JSON.stringify({ width, measured, proposed }));
    } else {
      console.log(JSON.stringify({ width, measured }));
      assert.equal(measured.scrollWidth, width);
      assert.equal(measured.buttons.length, fixture.count);
      for (const button of measured.buttons) {
        assert(button.width >= fixture.minimum && button.height >= fixture.minimum, JSON.stringify(button));
        assert(button.hit && button.left >= 0 && button.right <= width, JSON.stringify(button));
      }
    }
  }
  if (exercise) {
    await page.setViewportSize({ width: fixture.widths[0], height: 844 });
    const language = locale === "de" ? { label: "English", code: "en" } : { label: "Deutsch", code: "de" };
    const panel = page.getByRole("button", { name: "Panel", exact: true });
    const wasOpen = await panel.getAttribute("aria-pressed");
    await panel.tap();
    assert.notEqual(await panel.getAttribute("aria-pressed"), wasOpen);
    await panel.tap();
    assert.equal(await panel.getAttribute("aria-pressed"), wasOpen);
    await page.getByRole("button", { name: language.label, exact: true }).tap();
    await page.waitForFunction(code => document.documentElement.lang === code, language.code, { timeout: 15000 });
    await page.locator('[id="playground.navbar.roles.viewer"]').tap();
    await page.locator('[data-surface-role="viewer"] canvas').first().waitFor({ state: "visible", timeout: 30000 });
    await page.locator('[id="playground.navbar.roles.editor"]').tap();
    await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 30000 });
    console.log(JSON.stringify({ exercise: true, width: fixture.widths[0], language: language.code, roles: ["viewer", "editor"] }));
  }
} finally {
  await browser.close();
}
