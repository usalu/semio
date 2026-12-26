import assert from "node:assert/strict";
import { close, session } from "./checks-lib.mjs";

const url = process.argv[2];
if (!url) throw new Error("usage: sphere-diameter-pointer-run.mjs <url>");

const s = await session(url);
try {
  await s.open();
  await s.newDocument();
  assert(await s.page.evaluate(() => matchMedia("(pointer: fine)").matches), "a fine pointer must exercise the desktop tool band");
  await s.search("sphere");
  const before = await s.snap();
  await s.click(90, 330);
  const choices = s.page.locator("#cad-play-shape [data-slot='window-tool-value']");
  const value = choices.filter({ hasText: /^Diameter:/ });
  await value.waitFor({ state: "visible", timeout: 5000 });
  const hit = await value.evaluate(button => {
    const bounds = button.getBoundingClientRect();
    const target = document.elementFromPoint(bounds.left + bounds.width / 2, bounds.top + bounds.height / 2);
    window.__cadDiameterClick = false;
    button.addEventListener("click", event => { window.__cadDiameterClick = event.isTrusted; }, { once: true });
    return { pointerEvents: getComputedStyle(button).pointerEvents, target: target?.closest("[data-slot]")?.getAttribute("data-slot"), hitsButton: button.contains(target) };
  });
  assert.equal(hit.pointerEvents, "auto", JSON.stringify(hit));
  assert(hit.hitsButton, "the center of the value button must win pointer hit testing: " + JSON.stringify(hit));
  await value.click({ timeout: 5000 });
  assert(await s.page.evaluate(() => window.__cadDiameterClick), "the option must receive the trusted browser click");
  await value.and(s.page.locator('[aria-pressed="true"]')).waitFor({ state: "visible", timeout: 5000 });
  const radius = choices.filter({ hasText: /^Radius:/ });
  if (await radius.count()) assert.equal(await radius.getAttribute("aria-pressed"), "false", "Radius must no longer be selected");
  assert.deepEqual(await s.snap(), before, "button activation must leave the drawing untouched");
  console.log("Sphere viewport pick and Diameter selection passed with a fine pointer");
} finally {
  await s.close();
  await close();
}
