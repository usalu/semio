/** ⌨️ Checks keyboard navigation and command feedback against the packed Pages build. */
import assert from "node:assert/strict";
import { close, session, shape } from "./checks-lib.mjs";

const s = await session(process.argv[2]);
const { page } = s;
const modifier = process.platform === "darwin" ? "Meta" : "Control";
const results = [];

async function check(name, run) {
  try {
    await run();
    results.push({ name, passed: true });
  } catch (error) {
    results.push({ name, passed: false, error: error.message.split("\n")[0] });
  }
}

async function tabTo(locator, label) {
  await locator.waitFor({ state: "visible", timeout: 5000 });
  const focused = () => locator.evaluate(el => el === document.activeElement);
  for (let step = 0; step < 100 && !await focused(); step++) await page.keyboard.press("Tab");
  assert.ok(await focused(), `Tab did not reach ${label}`);
}

try {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await s.open();
  await check("reduced-motion viewport opens", async () => {
    assert.ok(await page.evaluate(() => matchMedia("(prefers-reduced-motion: reduce)").matches));
    assert.ok(await s.count());
  });

  await check("named File menu opens and restores keyboard focus", async () => {
    const file = page.getByRole("menuitem", { name: "File", exact: true });
    await tabTo(file, "the named File menu");
    await page.keyboard.press("Enter");
    await page.getByRole("menu").first().waitFor({ state: "visible", timeout: 5000 });
    await page.keyboard.press("Escape");
    assert.ok(await file.evaluate(el => el === document.activeElement), "File menu lost focus on Escape");
  });

  await check("named Shape viewport is reachable from keyboard", async () => {
    const viewport = page.locator(shape);
    assert.ok(await viewport.getAttribute("aria-label"));
    assert.equal(await viewport.getAttribute("role"), "group");
    await tabTo(viewport, "the Shape viewport");
  });

  await check("Select All and Escape work from keyboard", async () => {
    const had = await s.count();
    await page.keyboard.press(`${modifier}+a`);
    const selection = () => s.selected({allowUnmounted: true});
    await page.waitForFunction(count => {
      const host = document.querySelector("#cad-play-shape .semio-world-3d-host");
      return JSON.parse(host?.dataset.selectionJson ?? "{}").selectedIds?.length === count;
    }, had, { timeout: 12000 }).catch(async () => {
      throw new Error("Select All expected " + had + " selected objects, received " + JSON.stringify(await selection()));
    });
    await page.keyboard.press("Escape");
    await page.waitForFunction(() => {
      const host = document.querySelector("#cad-play-shape .semio-world-3d-host");
      return (JSON.parse(host?.dataset.selectionJson ?? "{}").selectedIds?.length ?? 0) === 0;
    }, undefined, { timeout: 12000 }).catch(async () => {
      throw new Error("Escape left selection " + JSON.stringify(await selection()));
    });
  });

  await check("Box opens from keyboard and Escape preserves the model", async () => {
    const before = await s.snap();
    const idle = await s.step();
    await page.keyboard.press("Shift+B");
    await page.waitForFunction(previous => {
      const step = document.querySelector("#cad-play-shape [data-slot=window-tool-step-text]")?.textContent?.trim();
      return step && step !== previous;
    }, idle.trim(), { timeout: 10000 }).catch(error => { throw new Error(`The tool prompt did not change after Shift+B: ${error.message}`); });
    await page.keyboard.press("Escape");
    await page.waitForFunction(previous => {
      const step = document.querySelector("#cad-play-shape [data-slot=window-tool-step-text]")?.textContent?.trim() ?? "-";
      return step === previous;
    }, idle.trim(), { timeout: 10000 }).catch(error => { throw new Error(`Escape did not restore the idle tool prompt: ${error.message}`); });
    assert.deepEqual(await s.snap(), before);
  });
} finally {
  await s.close();
  await close();
}

console.log(JSON.stringify(results, null, 2));
if (results.some(result => !result.passed)) process.exitCode = 1;
