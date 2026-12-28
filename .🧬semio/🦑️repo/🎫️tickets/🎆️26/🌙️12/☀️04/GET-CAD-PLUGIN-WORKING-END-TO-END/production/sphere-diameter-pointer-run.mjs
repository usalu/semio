import assert from "node:assert/strict";
import { close, session } from "./checks-lib.mjs";

const url = process.argv[2];
if (!url) throw new Error("usage: sphere-diameter-pointer-run.mjs <url>");

const s = await session(url);
try {
  await s.page.addInitScript(() => {
    window.__cadDiameterEvents = [];
    for (const type of ["pointerdown", "pointerup", "click"]) {
      window.addEventListener(type, event => {
        if (!window.__cadWatchDiameter) return;
        const target = event.target instanceof Element ? event.target : null;
        const button = target?.closest("button");
        window.__cadDiameterEvents.push({ type, trusted: event.isTrusted, x: event.clientX, y: event.clientY, slot: target?.closest("[data-slot]")?.getAttribute("data-slot"), value: button?.textContent?.trim(), shape: button?.closest("#cad-play-shape") !== null, connected: button?.isConnected });
      }, { capture: true });
    }
  });
  await s.open();
  if (!process.argv.includes("--reuse-example")) await s.newDocument();
  assert(await s.page.evaluate(() => matchMedia("(pointer: fine)").matches), "a fine pointer must exercise the desktop tool band");
  await s.interaction("sphere");
  const before = await s.snap();
  const startStep = await s.step();
  assert.match(startStep, /cent(?:er|re)/iu, "sphere must begin at its center step");
  const viewport = s.page.locator("#cad-play-shape [data-engagement-viewport]");
  const point = await viewport.evaluate(surface => {
    const area = surface.getBoundingClientRect();
    const candidates = [[90, 330], ...[[0.25, 0.35], [0.35, 0.55], [0.6, 0.5]].map(([x, y]) => [area.left + x * area.width, area.top + y * area.height])];
    return candidates.find(([x, y]) => document.elementFromPoint(x, y)?.closest("[data-engagement-viewport]") === surface);
  });
  assert(point, "a trusted click must hit the Shape drawing surface");
  await s.click(...point);
  await s.page.waitForFunction(previous => {
    const prompt = document.querySelector("#cad-play-shape [data-slot=window-tool-step-text]")?.textContent?.trim();
    return Boolean(prompt && prompt !== previous && /radius|diameter/iu.test(prompt));
  }, startStep, { timeout: 5000 });
  const choices = s.page.locator("#cad-play-shape [data-slot='window-tool-value']");
  const value = choices.filter({ hasText: /^Diameter:/ });
  await value.waitFor({ state: "visible", timeout: 5000 });
  const hit = await value.evaluate(button => {
    const bounds = button.getBoundingClientRect();
    const target = document.elementFromPoint(bounds.left + bounds.width / 2, bounds.top + bounds.height / 2);
    window.__cadWatchDiameter = true;
    const describe = element => {
      const { x, y, width, height } = element.getBoundingClientRect();
      const style = getComputedStyle(element);
      return { slot: element.getAttribute("data-slot"), dock: element.getAttribute("data-dock"), x, y, width, height, position: style.position, zIndex: style.zIndex, bottom: style.bottom, paddingBottom: style.paddingBottom, clearance: style.getPropertyValue("--window-frame-bottom-clearance"), pointerEvents: style.pointerEvents };
    };
    const hitsButton = button.contains(target);
    const diagnostic = hitsButton ? undefined : {
      button: describe(button),
      ancestors: [button.parentElement, button.closest("[data-slot=window-tool-step]"), button.closest("[data-slot=window-tool-band]")?.firstElementChild, button.closest("[data-slot=window-tool-band]"), button.closest("[data-slot=window-body]"), button.closest("[data-window-frame]")].filter(Boolean).map(describe),
      hits: document.elementsFromPoint(bounds.left + bounds.width / 2, bounds.top + bounds.height / 2).slice(0, 8).map(describe),
    };
    return { pointerEvents: getComputedStyle(button).pointerEvents, target: target?.closest("[data-slot]")?.getAttribute("data-slot"), hitsButton, diagnostic };
  });
  assert.equal(hit.pointerEvents, "auto", JSON.stringify(hit));
  assert(hit.hitsButton, "the center of the value button must win pointer hit testing: " + JSON.stringify(hit));
  await value.click({ timeout: 5000 });
  const events = await s.page.evaluate(() => window.__cadDiameterEvents);
  console.log(JSON.stringify({ events, diameterPressed: await value.getAttribute("aria-pressed") }));
  assert(events.some(event => event.type === "click" && event.trusted && event.shape && /^Diameter:/u.test(event.value ?? "")), "the Diameter option must receive the trusted browser click");
  await value.and(s.page.locator('[aria-pressed="true"]')).waitFor({ state: "visible", timeout: 5000 });
  const radius = choices.filter({ hasText: /^Radius:/ });
  if (await radius.count()) assert.equal(await radius.getAttribute("aria-pressed"), "false", "Radius must no longer be selected");
  assert.deepEqual(await s.snap(), before, "button activation must leave the drawing untouched");
  console.log("Sphere viewport pick and Diameter selection passed with a fine pointer");
} catch (error) {
  const navigation = await s.page.locator("button, [role=tab]").evaluateAll(nodes => nodes.map(node => ({ text: (node.getAttribute("aria-label") ?? node.textContent ?? "").trim().slice(0, 100), slot: node.getAttribute("data-slot") })).filter(node => node.text).slice(0, 40)).catch(() => []);
  console.log(JSON.stringify({ navigation, logs: s.logs }));
  throw error;
} finally {
  await s.close();
  await close();
}
