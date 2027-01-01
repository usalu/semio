/** 🤝️ Exercises one stored drawing in two real tabs, including viewer handover and reload. */
import assert from "node:assert/strict";
import { pinnedNavigationV1 } from "./🔒️release-pin.mjs";

/** 💾️ Flushes the active Draw document through the browser save barrier. */
export async function settleDrawSaveV1(page) {
  await page.evaluate(async () => {
    const pending = [];
    window.dispatchEvent(new CustomEvent("semio:before-update", { detail: { waitUntil: promise => pending.push(promise) } }));
    if (!pending.length) throw Error("The document save barrier is not attached");
    await Promise.all(pending);
  });
}

export async function tabHandoverJourneyV1(draw, { url, manifestUrl, pin, validate, ready, shapes }) {
  assert(pin, "The two-tab journey requires an exact production release pin");
  const first=draw.page, context=first.context(), second=await context.newPage(), errors=[];
  second.on("pageerror",error=>errors.push(String(error)));
  second.on("console",message=>{if(message.type()==="error" || message.type()==="warning" && message.text().includes("refused: dispatch-failed")) errors.push(message.text());});
  await second.routeWebSocket(address=>address.host===url.host && address.searchParams.has("token"),()=>undefined);
  const state=(page,name)=>page.locator(`[data-semio-save-state="${name}"]`).first().waitFor({state:"visible",timeout:90000});
  const navigate=async(action)=>{
    await pinnedNavigationV1(second,manifestUrl,pin,validate,action);
    await second.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:90000});
    assert.equal(await second.evaluate(()=>document.documentElement.dataset.semioOsReady),ready);
  };
  const canvas=page=>page.locator('[data-surface-role="editor"]:visible [data-ui-node-key="drawing.play.composite"] canvas:visible').first();
  const counts=async(page,expected)=>{
    const status=page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
    if(!await status.isVisible())await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click({timeout:15000});
    await page.waitForFunction(n=>{const match=document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent?.match(/(\d+) (?:layers?|Ebenen?)/);return match && Number(match[1])===n;},expected,{timeout:60000});
  };
  try {
    await draw.rectangle(shapes.first,1);
    await settleDrawSaveV1(first);await state(first,"saved");
    await navigate(()=>second.goto(url.href,{waitUntil:"domcontentloaded",timeout:60000}));
    await state(second,"browser-follower");
    await second.locator('[data-surface-role="viewer"]:visible canvas:visible').first().waitFor({state:"visible",timeout:90000});
    assert.equal(await second.locator('[data-surface-role="editor"]:visible canvas:visible').count(),0,"The second tab starts read-only");
    await second.locator('[data-semio-save-state="browser-follower"] button').first().click({timeout:15000});
    await state(first,"browser-follower");
    await canvas(second).waitFor({state:"visible",timeout:90000});
    await counts(second,1);
    await state(second,"saved");
    await second.waitForFunction(() => {
      const surface = document.querySelector('[data-surface-role="editor"] [data-drawing-surface]');
      if (!surface || surface.closest("[inert]")) return false;
      surface.focus({ preventScroll: true });
      return document.activeElement === surface;
    }, undefined, { timeout: 15000 });
    const cursorState = phase => second.locator(`[data-canvas-keyboard-cursor="${phase}"]`).first().waitFor({ state: "attached", timeout: 15000 });
    await second.keyboard.press("r");
    await second.keyboard.press("ArrowRight");
    await second.locator('[id="shapeRect"][aria-pressed="true"]').first().waitFor({ state: "attached", timeout: 15000 });
    await second.waitForFunction(() => document.querySelector('[data-surface-role="editor"] [data-drawing-surface]')
      ?.getAttribute("data-canvas-keyboard-utility") === "shapeRect", undefined, { timeout: 15000 });
    await cursorState("up");
    await second.keyboard.press("Enter");
    await cursorState("down");
    await second.keyboard.press("Shift+ArrowRight");
    await second.keyboard.press("Shift+ArrowDown");
    await second.keyboard.press("Enter");
    await cursorState("up");
    await counts(second,2);await settleDrawSaveV1(second);await state(second,"saved");
    await navigate(()=>second.reload({waitUntil:"domcontentloaded",timeout:60000}));
    await canvas(second).waitFor({state:"visible",timeout:90000});await counts(second,2);await state(second,"saved");
    assert.deepEqual(errors,[],errors.join("\n"));
    return {followerBeforeTakeover:true,originalBecameFollower:true,layersAfterReload:2,releaseVersion:pin.version};
  } finally {await second.close().catch(()=>undefined);}
}
