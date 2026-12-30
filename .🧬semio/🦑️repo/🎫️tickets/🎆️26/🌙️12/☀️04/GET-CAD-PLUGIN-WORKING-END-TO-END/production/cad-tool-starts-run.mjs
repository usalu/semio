import assert from "node:assert/strict";
import { close, session } from "./checks-lib.mjs";
import toolCases from "./cad-tool-starts.instances.json" with { type: "json" };
import germanCases from "./cad-de-tool-starts.instances.json" with { type: "json" };

const url = process.argv[2];
if (!url) throw Error("Provide the URL of the pinned CAD candidate");
const german = process.argv.includes("--german");
const locale = german ? "de-DE" : "en-US";
const cases = german ? germanCases : toolCases.map(name => ({ name, prompt: "" }));
const s = await session(url, undefined, { locale });
try {
  if (german) await s.page.addInitScript(() => localStorage.setItem("ui.chrome.locale", "de"));
  await s.open();
  const window = s.page.locator("#cad-play-shape:visible");
  const toolStep = window.locator('[data-slot="window-tool-step-text"]:visible');
  await toolStep.waitFor({ state: "hidden", timeout: 5000 });
  await s.page.evaluate(() => {
    const pane = document.querySelector("#cad-play-shape");
    const timing = window.cadToolTiming = { click: null, prompt: null };
    pane.addEventListener("click", event => {
      if (event.isTrusted && event.target instanceof Element && event.target.closest('[data-slot="window-action-pane"] [role="treeitem"]')) {
        timing.click = performance.now();
        timing.prompt = null;
      }
    }, { capture: true });
    const observer = new MutationObserver(() => {
      if (timing.click === null || timing.prompt !== null) return;
      const step = pane.querySelector('[data-slot="window-tool-step-text"]');
      if (step?.textContent?.trim() && step.getClientRects().length) timing.prompt = performance.now();
    });
    observer.observe(pane, { childList: true, subtree: true, characterData: true, attributes: true });
  });
  const scene = await s.snap();
  assert(scene.length, "A loaded example is required");
  const started = [];
  for (const { name, prompt } of cases) {
    const start = performance.now();
    await s.interaction(name);
    await toolStep.waitFor({ state: "visible", timeout: 5000 });
    await s.page.waitForFunction(() => window.cadToolTiming.prompt !== null, undefined, { timeout: 5000 });
    const text = (await toolStep.innerText()).trim();
    assert(text, name + " did not publish an active step");
    if (prompt) assert.ok(text.includes(prompt), `${name} must show its German prompt. Received ${text}`);
    const trustedClickToPromptMs = await s.page.evaluate(() => Math.round(window.cadToolTiming.prompt - window.cadToolTiming.click));
    started.push({ name, prompt: text, trustedClickToPromptMs, automationElapsedMs: Math.round(performance.now() - start) });
    await s.page.mouse.move(240, 280);
    await s.page.keyboard.press("Escape");
    await toolStep.waitFor({ state: "hidden", timeout: 5000 });
    assert.deepEqual(await s.snap(), scene, name + " left a model change after Escape");
    await s.page.evaluate(() => { window.cadToolTiming.click = null; window.cadToolTiming.prompt = null; });
  }
  assert.equal(await s.stopped(), null);
  console.log(JSON.stringify({ locale, tools: started.length, initialObjects: scene.length, started }, null, 2));
} finally {
  await s.close();
  await close();
}
