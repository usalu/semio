/** 🌍️ Compare a real worker detail transition across installed browser engines. */
import assert from "node:assert/strict";
import { chromium, webkit } from "playwright";

const [baseline, candidate, ...selected] = process.argv.slice(2);
const engines = { chromium, webkit };
const figure = '[data-viewer] [data-stage] [data-staffage-figure][data-fit="paper"]';
const ink = `${figure} svg`;
const cases = [
  { route: "/#/humans/person-pushing-bicycle", poses: ["walk-heel-strike-l", "parking-raises-wheel"], style: "realistic" },
  { route: "/#/components/reclaimed-cast-iron-bathtub", poses: ["reinstalled", "filled"], style: "retro" },
];
const address = (origin, target, pose) => `${origin}${target.route}?${new URLSearchParams({ vp: "front", st: target.style, scale: "50", pose, view: "dark-line" })}`;
const settings = { viewport: { width: 1280, height: 800 }, reducedMotion: "reduce", locale: "en-US" };

for (const name of selected.length === 0 ? Object.keys(engines) : selected) {
  const browser = await engines[name].launch(name === "chromium" ? { channel: "chrome" } : {});
  const errors = [];
  const open = async (origin, target, pose) => {
    const page = await browser.newPage(settings);
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto(address(origin, target, pose));
    await page.locator(ink).waitFor({ timeout: 45_000 });
    await page.waitForFunction(() => {
      const viewer = document.querySelector("[data-viewer]");
      return viewer?.querySelector('[data-stage][aria-busy="true"]') === null && !/Loading the .* rendition/i.test(viewer.innerText);
    }, undefined, { timeout: 45_000 });
    return page;
  };
  try {
    for (const target of cases) {
      const { poses, style } = target;
      const reference = await open(baseline, target, poses[1]);
      const expected = await reference.locator(ink).evaluate(svg => svg.outerHTML);
      await reference.close();
      if (style !== "realistic") {
        const plain = await open(baseline, { ...target, style: "realistic" }, poses[1]);
        assert.notEqual(await plain.locator(ink).evaluate(svg => svg.outerHTML), expected, `${name} styled fixture`);
        await plain.close();
      }
      const page = await open(candidate, target, poses[0]);
      const before = await page.locator(ink).evaluate(svg => svg.outerHTML);
      assert.notEqual(before, expected, `${name} pose fixtures`);
      const choice = page.locator(`[data-card="${poses[1]}"]`);
      await choice.click();
      await page.waitForFunction(({ ink, expected }) => document.querySelector(ink)?.outerHTML === expected, { ink, expected }, { timeout: 45_000 });
      assert.equal(await choice.getAttribute("aria-checked"), "true");
      await page.close();
      console.log(JSON.stringify({ engine: name, style, exactSvg: true, clickedPose: poses[1] }));
    }
    assert.deepEqual(errors, [], `${name} page errors`);
  } finally {
    await browser.close();
  }
}
