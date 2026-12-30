/** 🗂️ Mounts the gallery in the requested browser and checks its access tree and native button behavior. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { resolve } from "node:path";
import lodash from "lodash";
import fixture from "./🧫️gallery.json";

for (const { columns, start, keys, focused } of fixture.keyboard) {
  const rows = lodash.chunk(lodash.range(fixture.visibleCards.length), columns);
  let current = start;
  const expected = keys.map(key => {
    const rowIndex = rows.findIndex(row => row.includes(current));
    const column = rows[rowIndex]!.indexOf(current);
    const next = {
      ArrowLeft: rows[rowIndex]?.[column - 1],
      ArrowRight: rows[rowIndex]?.[column + 1],
      ArrowUp: rows[rowIndex - 1]?.[column] ?? lodash.last(rows[rowIndex - 1] ?? []),
      ArrowDown: rows[rowIndex + 1]?.[column] ?? lodash.last(rows[rowIndex + 1] ?? []),
    };
    current = next[key as keyof typeof next] ?? current;
    return current;
  });
  assert.deepEqual(expected, focused);
}

const root = resolve(import.meta.dir, "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, firefox, webkit } = await import("@playwright/test");
const engines = { chromium, firefox, webkit };
const engine = process.argv[2] ?? "chromium";
if (engine !== "chromium" && engine !== "firefox" && engine !== "webkit") throw Error(`Unknown browser ${engine}`);
const bundle = await Bun.build({ entrypoints: [`${import.meta.dir}/📜️gallery-mount.tsx`], target: "browser" });
if (!bundle.success) throw Error(bundle.logs.join("\n"));
const generated = resolve(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const profile = await mkdtemp(resolve(generated, `${engine}-gallery-`));
let browser;
try {
  browser = await engines[engine].launchPersistentContext(profile);
  const page = await browser.newPage();
  await page.setContent('<div id="root"></div>');
  await page.addScriptTag({ type: "module", content: await bundle.outputs[0]!.text() });
  const region = page.getByRole("region", { name: fixture.region });
  const buttons = region.getByRole("button");
  await buttons.first().waitFor();
  for (const [index, name] of fixture.visibleCards.entries()) {
    assert.equal(await region.getByRole("button", { name, exact: true }).count(), 1);
    assert.equal(await buttons.nth(index).isVisible(), true);
  }
  assert.equal(await buttons.first().getAttribute("aria-current"), "true");
  assert.equal(await region.locator("img").count(), 0);
  await page.evaluate(() => window.dispatchEvent(new Event("gallery-test-previews")));
  await region.locator("img").first().waitFor();
  assert.equal(await region.locator("img").count(), fixture.imageCount);
  assert.equal(await buttons.first().getAttribute("aria-current"), "true");
  await buttons.last().evaluate(button => button.addEventListener("pointerenter", () => { button.dataset.pointed = "yes"; }, { once: true }));
  await page.mouse.move(0, 0);
  await buttons.last().hover();
  assert.equal(await buttons.last().getAttribute("data-pointed"), "yes");
  const grid = region.getByRole("list");
  for (const { columns, start, keys, focused } of fixture.keyboard) {
    await grid.evaluate((element, count) => {
      element.style.display = "grid";
      element.style.gridTemplateColumns = `repeat(${count}, 1fr)`;
    }, columns);
    await buttons.nth(start).focus();
    for (const [index, key] of keys.entries()) {
      await page.keyboard.press(key);
      assert.equal(await buttons.nth(focused[index]!).evaluate(button => document.activeElement === button), true, key);
    }
  }
  assert.equal(await page.locator("#root").getAttribute("data-activations"), null);
  await region.getByRole("button", { name: "Door.jpg Excluded", exact: true }).press("Enter");
  assert.deepEqual(JSON.parse((await page.locator("#root").getAttribute("data-activation"))!), fixture.activation);
  assert.equal(await page.locator("#root").getAttribute("data-activations"), "1");
  await region.getByRole("button", { name: "Door.jpg Excluded", exact: true }).press("Space");
  assert.equal(await page.locator("#root").getAttribute("data-activations"), "2");
  console.log(`${engine} gallery accessible names, hover, selection and keyboard route passed`);
} finally {
  await browser?.close();
  await rm(profile, { recursive: true, force: true });
}
