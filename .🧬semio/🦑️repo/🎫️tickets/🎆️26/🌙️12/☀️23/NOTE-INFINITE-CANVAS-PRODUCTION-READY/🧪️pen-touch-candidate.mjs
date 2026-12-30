/** 🖊️ Exercises trusted emulated pen and touch delivery against an exact local Note release. */
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { requireCandidateRelease } from "./📦️candidate-release.mjs";
import { blocks, canvasSelector, clearNote, journey, scene, servedSiteIdentity, settled, spot, until, utility } from "./🐍️journey-lib.mjs";

const origin = process.env.SEMIO_PROBE_URL;
const artifact = process.env.NOTE_CANDIDATE_ARTIFACT;
const worldSelector = canvasSelector + " [data-ink-world]";
const inputs = ["pointerdown", "pointermove", "pointerup", "pointercancel", "gotpointercapture", "lostpointercapture"];
const strokes = items => items.filter(block => block.kind === "stroke");

async function observe(page) {
  await page.evaluate(({ selector, worldSelector, inputs }) => {
    const canvas = document.querySelector(selector);
    const world = document.querySelector(worldSelector);
    const trace = globalThis.__notePenProbe = { events: [], cameras: [] };
    const snapshot = () => {
      const transform = world.style.transform;
      if (trace.cameras.at(-1) !== transform) trace.cameras.push(transform);
    };
    snapshot();
    new MutationObserver(snapshot).observe(world, { attributes: true, attributeFilter: ["style"] });
    for (const type of inputs) window.addEventListener(type, event => {
      if (!event.composedPath().includes(canvas)) return;
      trace.events.push({ type, trusted: event.isTrusted, device: event.pointerType, id: event.pointerId, x: event.clientX, y: event.clientY, pressure: event.pressure });
    }, { capture: true, passive: true });
  }, { selector: canvasSelector, worldSelector, inputs });
}

async function observed(page, after, type, device, point) {
  try {
    const handle = await page.waitForFunction(({ after, type, device, point }) =>
      globalThis.__notePenProbe.events.slice(after).find(event =>
        event.type === type && event.device === device && event.trusted
        && (!point || (Math.abs(event.x - point.x) <= 2 && Math.abs(event.y - point.y) <= 2))),
    { after, type, device, point }, { timeout: 2500 });
    try { return await handle.jsonValue(); } finally { await handle.dispose(); }
  } catch (error) {
    throw Error("Input delivery inconclusive: no trusted " + device + " " + type + " on the canvas", { cause: error });
  }
}

async function exercise(page, context, out, touchFirst, check) {
  await clearNote(page);
  await utility(page, "Pencil", "Stift");
  const baseline = await settled(page);
  const oldIds = new Set((await blocks(page)).map(block => block.id));
  const camera = (await scene(page)).document.camera;
  const baselineCamera = JSON.stringify(camera);
  await observe(page);
  const canvasBox = await page.locator(canvasSelector).first().boundingBox();
  if (!canvasBox) throw Error("Input delivery inconclusive: no canvas bounds");
  const path = await Promise.all([[.23,.58],[.28,.58],[.33,.58],[.38,.58],[.43,.58],[.48,.58]].map(([x,y]) => spot(page,x,y)));
  const touchPath = await Promise.all([[.70,.69],[.80,.75]].map(([x,y]) => spot(page,x,y)));
  const cdp = await context.newCDPSession(page);
  const version = await cdp.send("Browser.getVersion");
  const action = async (command, payload, expected, device, point) => {
    const after = await page.evaluate(() => globalThis.__notePenProbe.events.length);
    await cdp.send(command, payload);
    return observed(page, after, expected, device, point);
  };
  const pen = (kind, point) => {
    const [type, expected, button, buttons] = {
      down: ["mousePressed", "pointerdown", "left", 1],
      move: ["mouseMoved", "pointermove", "none", 1],
      up: ["mouseReleased", "pointerup", "left", 0],
    }[kind];
    return action("Input.dispatchMouseEvent", { type, ...point, pointerType: "pen", button, buttons, clickCount: kind === "move" ? 0 : 1, force: buttons ? .60 : 0 }, expected, "pen", point);
  };
  const touch = (kind, point) => {
    const [type, expected] = {
      down: ["touchStart", "pointerdown"],
      move: ["touchMove", "pointermove"],
      up: ["touchEnd", "pointerup"],
    }[kind];
    return action("Input.dispatchTouchEvent", { type, touchPoints: point ? [{ ...point, id: 17, force: .50 }] : [] }, expected, "touch", point);
  };
  try {
    let finger;
    if (touchFirst) finger = await touch("down", touchPath[0]);
    const tip = await pen("down", path[0]);
    check("trusted pen press carries pressure", tip.pressure > 0, tip);
    const tipAtStart = await pen("move", path[1]);
    if (!touchFirst) finger = await touch("down", touchPath[0]);
    const fingerMove = await touch("move", touchPath[1]);
    const overlappingTip = await pen("move", path[2]);
    const fingerEnd = await touch("up");
    for (const point of path.slice(3, -1)) await pen("move", point);
    const tipEnd = await pen("up", path.at(-1));
    const inputTrace = await page.evaluate(() => globalThis.__notePenProbe);
    const indexOf = (type, id) => inputTrace.events.findIndex(event => event.type === type && event.id === id);
    const penDown = indexOf("pointerdown", tip.id), penUp = indexOf("pointerup", tip.id);
    const touchDown = indexOf("pointerdown", finger.id), touchUp = indexOf("pointerup", finger.id);
    const overlap = penDown >= 0 && touchDown >= 0 && penUp > touchDown && touchUp > penDown
      && !inputTrace.events.some((event, index) => event.type === "pointercancel" && (event.id === tip.id || event.id === finger.id) && index >= Math.min(penDown, touchDown) && index <= Math.max(penUp, touchUp));
    check("the overlapping pen and finger retain distinct pointer IDs", overlap && tip.id !== finger.id && [tipAtStart, overlappingTip, tipEnd].every(event => event.id === tip.id) && [fingerMove, fingerEnd].every(event => event.id === finger.id));
    await until(page, items => strokes(items).some(block => !oldIds.has(block.id)), 12000);
    const final = await settled(page);
    const drawn = strokes(await blocks(page)).filter(block => !oldIds.has(block.id));
    const points = drawn[0]?.points ?? [];
    const zoom = Number(camera?.zoom), lastPenMove = path.at(-2);
    const endX = (lastPenMove.x - path[0].x) / zoom, tolerance = 2 / zoom;
    const onPenLine = Number.isFinite(zoom) && zoom > 0 && points.length >= 2 && points.every(point => Array.isArray(point) && Number.isFinite(point[0]) && Number.isFinite(point[1]) && point[0] >= -tolerance && point[0] <= endX + tolerance && Math.abs(point[1]) <= tolerance);
    const lastX = points.at(-1)?.[0];
    const originX = (path[0].x - canvasBox.x - Number(camera?.x)) / zoom;
    const originY = (path[0].y - canvasBox.y - Number(camera?.y)) / zoom;
    const originMatches = Number.isFinite(originX) && Number.isFinite(originY) && Math.abs(drawn[0]?.x - originX) <= tolerance && Math.abs(drawn[0]?.y - originY) <= tolerance;
    check("one horizontal pen stroke commits without finger samples", drawn.length === 1 && onPenLine && originMatches && Math.abs(points[0][0]) <= tolerance && Number.isFinite(lastX) && lastX >= endX * 0.5, { originX, originY, blockX: drawn[0]?.x, blockY: drawn[0]?.y, points });
    const trace = await page.evaluate(() => globalThis.__notePenProbe);
    check("the mixed gesture leaves the displayed and projected camera unchanged", trace.cameras.length === 1 && JSON.stringify((await scene(page)).document.camera) === baselineCamera, trace.cameras);
    check("the gesture changed the document", final !== baseline);
  } finally {
    const trace = await page.evaluate(() => globalThis.__notePenProbe);
    await writeFile(join(out, "inputs.json"), JSON.stringify({ version, touchFirst, trace }, null, 2) + "\n");
    await cdp.detach();
  }
}

await requireCandidateRelease(origin, artifact, servedSiteIdentity);
const reports = [];
for (const touchFirst of [false, true]) {
  const name = touchFirst ? "mixed-touch-pen-candidate" : "mixed-pen-touch-candidate";
  reports.push(await journey(name, (page, { context, out, check, artifact: running }) => {
    if (running !== artifact) throw Error("The release changed before opening the journey");
    return exercise(page, context, out, touchFirst, check);
  }, { context: { hasTouch: true } }));
}
await requireCandidateRelease(origin, artifact, servedSiteIdentity);
if (reports.some(report => report.artifact !== artifact || report.failed !== 0 || report.passed !== 5)) process.exitCode = 1;
