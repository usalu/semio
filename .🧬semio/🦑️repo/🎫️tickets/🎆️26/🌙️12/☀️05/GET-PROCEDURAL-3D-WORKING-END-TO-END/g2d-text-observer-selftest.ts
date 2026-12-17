/** 🧪️ Exercises the Text paint observer against Chromium's real Canvas2D and dock-like markup. */
import assert from "node:assert/strict";
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { captureGeneration2dTextPaint } from "./g2d-text-observer";
const browser = await launchBrowserV1();
try {
  const context = await browser.newContext();
  await context.addInitScript(captureGeneration2dTextPaint);
  const page = await context.newPage();
  await page.goto("data:text/html," + encodeURIComponent('<div data-slot="mode-dock-tab" data-window-id="preview-1"><button id="tab" role="tab" aria-selected="true" aria-controls="panel">Preview</button></div><div id="panel" role="tabpanel" aria-labelledby="tab"><div data-surface-id="generation2d.play.preview"><canvas id="good"></canvas></div><canvas id="other"></canvas></div>'));
  const observed = await page.evaluate(() => {
    const good = (document.getElementById("good") as HTMLCanvasElement).getContext("2d")!;
    good.font = '14px "Noto Emoji"'; good.textBaseline = "alphabetic";
    good.fillText("Grüße 東京 🐈", 10, 20); good.fillText("A&B", 10, 38);
    (document.getElementById("other") as HTMLCanvasElement).getContext("2d")!.fillText("ignore", 10, 20);
    document.getElementById("tab")!.setAttribute("aria-selected", "false"); good.fillText("ignore inactive", 10, 20);
    const state = globalThis as typeof globalThis & { generation2dTextPaints: Array<{ sequence: number; token: number; text: string; windowId: string; panelId: string; font: string; baseline: string }>; generation2dTextSurfaceTokens: WeakMap<Element, number> };
    const old = good.canvas.parentElement!; const oldToken = state.generation2dTextSurfaceTokens.get(old);
    const replacement = old.cloneNode(true) as Element; old.replaceWith(replacement);
    return { paints: state.generation2dTextPaints, oldToken, replacementToken: state.generation2dTextSurfaceTokens.get(replacement) ?? null };
  });
  const { paints, oldToken, replacementToken } = observed;
  assert.equal(oldToken, paints[0]!.token); assert.equal(replacementToken, null);
  assert.deepEqual(paints.map(p => p.text), ["Grüße 東京 🐈", "A&B"]);
  assert.deepEqual(paints.map(p => p.sequence), [1, 2]);
  assert.equal(paints[0]!.token, paints[1]!.token);
  assert.equal(paints[0]!.windowId, "preview-1"); assert.equal(paints[0]!.panelId, "panel");
  assert.match(paints[0]!.font, /14px.*Noto Emoji/); assert.equal(paints[0]!.baseline, "alphabetic");
  console.log("Chromium observed both scoped Text lines and excluded foreign/inactive paint");
  await context.close();
} finally { await browser.close(); }
