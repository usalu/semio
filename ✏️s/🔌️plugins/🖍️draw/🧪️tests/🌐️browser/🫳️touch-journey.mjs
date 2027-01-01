import assert from "node:assert/strict";
import { setTimeout as delay } from "node:timers/promises";
import { renderedColourBoundsV1 } from "./🎯️pixel-target.mjs";
import { canvasPixelsV1 } from "./📷️canvas-picture.mjs";
import { touchPinchPlanV1, touchDragPlanV1 } from "./🫳️touch-plan.mjs";
import { verifyTouchPersistenceV1 } from "./🫳️touch-persistence.mjs";
import { verifyInterruptedTouchMenuV1 } from "./🫳️touch-menu.mjs";
import fixture from "./🫳️touch-plan.json" with { type: "json" };

/** 🔤️ A real pinch must never hand focus to the armed text tool's waiting field. */
async function verifyTextToolPinchV1(draw) {
  await draw.key("t");
  await draw.keyboardReady("text");
  const box = await draw.canvas.boundingBox();
  assert(box, "The text tool has a visible canvas");
  const plan = touchPinchPlanV1(box, fixture);
  const witness = await draw.canvas.evaluateHandle((canvas, points) => {
    const host = canvas.closest("[data-drawing-surface]");
    const panel = host?.querySelector("[data-text-ahead-frame]");
    if (!host || !panel || points.some(({x,y}) => document.elementFromPoint(x,y) !== canvas)) throw Error("Text pinch needs an unobstructed canvas and its waiting field");
    const controller = new AbortController();
    const contacts = new Set();
    let focused = false;
    canvas.addEventListener("pointerdown", event => {
      if (event.isTrusted && event.pointerType === "touch") contacts.add(event.pointerId);
    }, {capture:true,signal:controller.signal});
    panel.addEventListener("focusin", () => { focused = true; }, {signal:controller.signal});
    return {
      read: () => ({contacts:contacts.size,focused,visible:getComputedStyle(panel).visibility !== "hidden"}),
      abort: () => controller.abort(),
    };
  }, plan.flatMap(step => step.touchPoints));
  const client = await draw.page.context().newCDPSession(draw.page);
  try {
    for (const step of plan) { await client.send("Input.dispatchTouchEvent", step); await delay(20); }
    const result = await witness.evaluate(probe => probe.read());
    assert.deepEqual(result, {contacts:2,focused:false,visible:false}, "Pinching with the text tool keeps its waiting field inactive");
    return result;
  } finally {
    await client.send("Input.dispatchTouchEvent", {type:"touchCancel",touchPoints:[]}).catch(()=>undefined);
    await client.detach();
    await witness.evaluate(probe => probe.abort());
    await witness.dispose();
  }
}

/** 🫳️ Pinches the mounted canvas with native Chromium touch, then checks the picture and document. */
export async function touchPinchJourneyV1(draw, colour, persistence) {
  await draw.rectangle(fixture.anchor, 1);
  await draw.recolour();
  const baseline = JSON.parse(await draw.saved()).layers;
  assert.equal(baseline.length, 1);
  const before = await renderedColourBoundsV1(await draw.picture(), colour);
  await draw.key("b");
  await draw.keyboardReady("pencil");
  const box = await draw.canvas.boundingBox();
  assert(box && box.width >= 120 && box.height >= 120, "The mobile canvas must have room for a pinch");
  const plan = touchPinchPlanV1(box, fixture);
  const points = plan.flatMap(step => step.touchPoints);
  assert(await draw.canvas.evaluate((canvas, points) => points.every(({x,y}) => document.elementFromPoint(x,y) === canvas), points), "All touch contacts must hit the visible canvas");
  await draw.canvas.evaluate(canvas => {
    const controller = new AbortController();
    window.__drawTouchCapture = {controller,events:[]};
    for (const type of ["pointerdown","pointermove","pointerup","pointercancel"]) canvas.addEventListener(type, event => {
      if (event.pointerType === "touch") window.__drawTouchCapture.events.push({type:event.type,id:event.pointerId,trusted:event.isTrusted});
    }, {capture:true,signal:controller.signal});
  });
  const client = await draw.page.context().newCDPSession(draw.page);
  try {
    for (const step of plan) { await client.send("Input.dispatchTouchEvent", step); await delay(20); }
  } finally {
    await client.send("Input.dispatchTouchEvent", {type:"touchCancel",touchPoints:[]}).catch(()=>undefined);
    await client.detach();
  }
  const events = await draw.page.evaluate(() => { const capture=window.__drawTouchCapture;capture.controller.abort();delete window.__drawTouchCapture;return capture.events; });
  const presses = events.filter(event=>event.type === "pointerdown");
  assert(events.every(event=>event.trusted) && new Set(presses.map(event=>event.id)).size === 2, "Chromium must deliver two trusted touch pointers to the canvas");
  const width = bounds => bounds.right-bounds.left+1;
  let after;
  for (let attempt=0;attempt<40;attempt++) {
    after=await renderedColourBoundsV1(await canvasPixelsV1(draw.canvas),colour).catch(()=>undefined);
    if (after && width(after) >= width(before)*fixture.minimumScale) break;
    await delay(100);
  }
  assert(after && width(after) >= width(before)*fixture.minimumScale, "Pinch must visibly enlarge the reference on the canvas");
  await draw.counts(1);
  const actual = JSON.parse(await draw.saved()).layers;
  assert.deepEqual(actual,baseline,"A two-finger pinch must not create or alter a drawing layer");
  await draw.key("r");
  await draw.keyboardReady("shapeRect");
  const editingBox=await draw.canvas.boundingBox();
  assert(editingBox, "The canvas must remain visible after pinch");
  const editPlan=touchDragPlanV1(editingBox,fixture.drag);
  assert(await draw.canvas.evaluate((canvas,points)=>points.every(({x,y})=>document.elementFromPoint(x,y)===canvas),editPlan.flatMap(step=>step.touchPoints)), "The editing contact must hit the canvas");
  await draw.canvas.evaluate(canvas=>{
    const controller=new AbortController();window.__drawTouchCapture={controller,events:[]};
    for (const type of ["pointerdown","pointermove","pointerup","pointercancel"]) canvas.addEventListener(type,event=>{
      if(event.pointerType==="touch")window.__drawTouchCapture.events.push({type:event.type,id:event.pointerId,trusted:event.isTrusted});
    },{capture:true,signal:controller.signal});
  });
  const editing=await draw.page.context().newCDPSession(draw.page);
  try { for(const step of editPlan){await editing.send("Input.dispatchTouchEvent",step);await delay(20);} }
  finally {await editing.send("Input.dispatchTouchEvent",{type:"touchCancel",touchPoints:[]}).catch(()=>undefined);await editing.detach();}
  const editEvents=await draw.page.evaluate(()=>{const capture=window.__drawTouchCapture;capture.controller.abort();delete window.__drawTouchCapture;return capture.events;});
  const editPresses=editEvents.filter(event=>event.type==="pointerdown");
  assert(editEvents.every(event=>event.trusted) && editPresses.length===1 && editEvents.some(event=>event.type==="pointerup"),"The next gesture must be one trusted and completed touch");
  await draw.counts(2);
  const edited=JSON.parse(await draw.saved()).layers;
  assert.equal(edited.length,2,"The touch drag creates exactly one layer");
  assert.deepEqual(edited[0],baseline[0],"The reference layer remains unchanged");
  const shape=edited[1];
  assert.equal(shape.kind,"shape");
  assert(shape.rect && Number.isFinite(shape.rect.width) && Number.isFinite(shape.rect.height) && shape.rect.width>0 && shape.rect.height>0,"The touch drag commits a non-degenerate rectangle");
  const mod = process.platform === "darwin" ? "Meta" : "Control";
  await draw.key(`${mod}+z`);
  await draw.counts(1);
  assert.deepEqual(JSON.parse(await draw.saved()).layers,baseline,"One undo removes the touch edit");
  await draw.key(`${mod}+Shift+z`);
  await draw.counts(2);
  assert.deepEqual(JSON.parse(await draw.saved()).layers,edited,"One redo restores the exact authored touch edit");
  const restored = await verifyTouchPersistenceV1(draw, edited, persistence);
  await draw.key("v");
  await draw.keyboardReady("selectDirect");
  const interruptedMenu = await verifyInterruptedTouchMenuV1(draw.canvas, fixture.interruptedMenu);
  assert.deepEqual(JSON.parse(await draw.saved()).layers, edited, "Interrupting a touch menu must preserve the recovered drawing");
  const textToolPinch = await verifyTextToolPinchV1(draw);
  assert.deepEqual(JSON.parse(await draw.saved()).layers, edited, "Pinching with the text tool preserves the drawing");
  return {viewport:fixture.viewport,before,after,textToolPinch,touchPointerIds:[...new Set(presses.map(event=>event.id))],editPointerId:editPresses[0].id,rectangle:shape.rect,restored,interruptedMenu,protocol:"Input.dispatchTouchEvent"};
}
