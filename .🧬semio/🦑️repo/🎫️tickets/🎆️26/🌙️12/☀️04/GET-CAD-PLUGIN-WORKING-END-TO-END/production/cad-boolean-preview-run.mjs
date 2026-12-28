/** 🔀️ Checks the trusted Boolean preview before Escape and before committing the exact same operands. */
import assert from "node:assert/strict";
import { Box3, Vector3 } from "three";
import { booleanUnionFixture, booleanUnionStepPayloads } from "./boolean-union-fixture.mjs";
import { close, session, shape, sleep, text } from "./checks-lib.mjs";

const url = process.argv[2];
if (!url) throw Error("Provide the URL of the pinned CAD candidate");
const payloads = await booleanUnionStepPayloads();
const expected = booleanUnionFixture.union;
const tolerance = 0.0001;
const s = await session(url, undefined, { locale: "en-US" });
const mod = process.platform === "darwin" ? "Meta" : "Control";
const host = s.page.locator(shape);
const step = s.page.locator('#cad-play-shape [data-slot="window-tool-step-text"]:visible');
const preview = () => host.evaluate(node => JSON.parse(node.getAttribute("data-engagement-preview-json") ?? "[]"));
const readScene = () => s.snap(shape, { allowUnmounted: true });
const ids = snapshot => snapshot.map(item => item.id).sort();
const geometry = snapshot => snapshot.map(({ id, geometry, position, rotation, scale }) => ({ id, geometry, position, rotation, scale }));

async function until(read, accepts, message, timeout = 20_000) {
  const end = performance.now() + timeout;
  let actual;
  do {
    actual = await read();
    if (accepts(actual)) return actual;
    await sleep(100);
  } while (performance.now() < end);
  throw Error(message + ": " + text(actual).slice(0, 1300));
}

async function selectExactly(snapshot) {
  await s.page.keyboard.press("Escape");
  const bounds = await host.boundingBox();
  assert(bounds, "Shape viewport is visible");
  await s.page.mouse.click(bounds.x + bounds.width * 0.23, bounds.y + bounds.height * 0.56);
  await s.page.keyboard.press(mod + "+a");
  await until(() => s.selected(), selection => text([...selection].sort()) === text(ids(snapshot)), "Viewport select-all did not select the exact visible objects");
}

function point(values) {
  assert(Array.isArray(values) && values.length === 3 && values.every(Number.isFinite), "Result vertex is a finite world point");
  return new Vector3(...values);
}

function coversEdge(segments, fixtureEdge) {
  const start = point(fixtureEdge[0]);
  const end = point(fixtureEdge[1]);
  const direction = end.clone().sub(start);
  const length = direction.length();
  assert(length > 0, "Fixture seam edge is nondegenerate");
  direction.divideScalar(length);
  const intervals = [];
  for (const [first, second] of segments) {
    const a = first.clone().sub(start), b = second.clone().sub(start);
    if (a.clone().cross(direction).length() > tolerance || b.clone().cross(direction).length() > tolerance) continue;
    const low = Math.min(a.dot(direction), b.dot(direction));
    const high = Math.max(a.dot(direction), b.dot(direction));
    if (high >= 0 && low <= length) intervals.push([low, high]);
  }
  intervals.sort(([a], [b]) => a - b);
  let covered = 0;
  for (const [low, high] of intervals) {
    if (low > covered + tolerance) return false;
    covered = Math.max(covered, high);
    if (covered >= length - tolerance) return true;
  }
  return false;
}

async function witness(snapshot) {
  await selectExactly(snapshot);
  if (process.env.CAD_PREVIEW_HOPS === "1") await s.page.evaluate(() => { window.cadPreviewHops = []; });
  await s.interaction("Boolean Union");
  await step.waitFor({ timeout: 5000 });
  const result = await until(preview, items => items.some(item => item.kind === "segment" && item.role === "result"), "The Boolean operation did not publish its result geometry", process.env.CAD_PREVIEW_HOPS === "1" ? 15_000 : 35_000);
  const segments = result.filter(item => item.kind === "segment" && item.role === "result").map(item => [point(item.from), point(item.to)]);
  const bounds = new Box3().setFromPoints(segments.flat());
  assert(bounds.min.distanceTo(point(expected.bounds.min)) <= tolerance, "Union preview minimum bounds differ: " + bounds.min.toArray());
  assert(bounds.max.distanceTo(point(expected.bounds.max)) <= tolerance, "Union preview maximum bounds differ: " + bounds.max.toArray());
  for (const edge of expected.seam) assert(coversEdge(segments, edge), "The Boolean preview omitted a concave edge " + text(edge));
  assert.deepEqual(geometry(await s.snap()), geometry(snapshot), "The model changed before union confirmation");
  return { segments: segments.length, bounds: [bounds.min.toArray(), bounds.max.toArray()], seamEdges: expected.seam.length };
}

let phase = "opening the CAD example";
try {
  if (process.env.CAD_PREVIEW_HOPS === "1") await s.page.addInitScript(() => {
    const markers = (value) => {
      if (!ArrayBuffer.isView(value)) return [];
      const bytes = new Uint8Array(value.buffer, value.byteOffset, Math.min(value.byteLength, 65_536));
      return new TextDecoder().decode(bytes).match(/previewResult|preview-result|engagementSubmit|engagement-submit|boolean-union|kernel:[ -~]{1,160}|not supported[ -~]{0,80}|not implemented[ -~]{0,80}|bad topology[ -~]{0,80}|could not build[ -~]{0,80}|invalid solid[ -~]{0,80}/gi) ?? [];
    };
    const record = (direction, value) => {
      if (!(window.cadPreviewHops?.length < 100) || value?.requestId === undefined) return;
      if (direction === "send") {
        const labels = markers(value.commandPage?.bytes);
        if (labels.length) window.cadPreviewHops.push({ direction, request: value.requestId, labels });
      } else {
        const effects = (value.value?.effects ?? []).flatMap(effect => {
          const label = effect.val?.params?.action;
          const labels = markers(effect.val?.payload ?? effect.val?.params?.args);
          return label === "previewResult" || labels.length ? [[effect.tag, label, labels]] : [];
        });
        const patches = (value.value?.uiPatches ?? []).flatMap(patch => Object.values(patch).flatMap(markers));
        if (effects.length || patches.length || value.error?.message) window.cadPreviewHops.push({ direction, request: value.requestId, effects, patches, fault: value.error?.message });
      }
    };
    const Real = window.Worker;
    window.Worker = class extends Real {
      constructor(...args) {
        super(...args);
        this.addEventListener("message", event => record("receive", event.data));
      }
      postMessage(value, second) {
        record("send", value);
        return super.postMessage(value, second);
      }
    };
  });
  await s.open();
  const stock = await s.snap();
  if (stock.length) {
    phase = "hiding the stock example";
    await selectExactly(stock);
    await s.interaction("Hide Selected");
    await until(readScene, scene => scene === null || scene.length === 0, "The stock example could not be hidden");
  }
  for (const [index, file] of payloads.entries()) {
    phase = "importing " + file.name;
    const [chooser] = await Promise.all([s.page.waitForEvent("filechooser", { timeout: 12000 }), s.interaction("Import CAD File")]);
    await chooser.setFiles(file);
    const imported = await until(readScene, scene => scene?.length === index + 1, "The STEP picker did not import exactly one solid", 45_000);
    if (index === 0 && process.env.CAD_PREVIEW_CONFIRM_DIAGNOSTIC !== "1") {
      phase = "showing an invalid union before confirmation";
      await selectExactly(imported);
      await s.interaction("Boolean Union");
      await step.waitFor({ timeout: 5000 });
      const refusal = s.page.locator('#cad-play-shape [data-slot="window-tool-step-result"]:visible');
      await until(() => refusal.allTextContents(), lines => lines.some(line => /a union needs at least two solids/u.test(line)), "The resolved preview refusal should be visible before pressing Enter");
      assert.deepEqual(await s.snap(), imported);
      await s.page.keyboard.press("Escape");
      await step.waitFor({ state: "hidden", timeout: 5000 });
    }
  }
  const imported = await s.snap();
  phase = "previewing before Escape";
  const cancelled = await witness(imported);
  await s.page.keyboard.press("Escape");
  await step.waitFor({ state: "hidden", timeout: 5000 });
  await until(preview, items => !items.some(item => item.role === "result"), "The cancelled Boolean preview stayed visible");
  assert.deepEqual(await s.snap(), imported);

  phase = "previewing before confirmation";
  const committed = await witness(imported);
  await s.page.keyboard.press("Enter");
  const united = await until(() => s.snap(), scene => scene.length === 1 && !ids(imported).includes(scene[0].id), "Union did not replace both operands atomically", 35_000);
  await s.page.keyboard.press(mod + "+z");
  const undone = await until(() => s.snap(), scene => text(ids(scene)) === text(ids(imported)), "Undo did not restore both inputs");
  assert.deepEqual(undone, imported);
  await s.page.keyboard.press(mod + "+Shift+z");
  const redone = await until(() => s.snap(), scene => text(ids(scene)) === text(ids(united)), "Redo did not restore the same union");
  assert.deepEqual(redone, united);
  assert.equal(await s.stopped(), null);
  console.log(text({ cancelled, committed, operandIds: ids(imported), resultIds: ids(united) }));
} catch (error) {
  const prompt = await step.allTextContents().catch(() => []);
  const notices = await s.said();
  const hops = await s.page.evaluate(() => window.cadPreviewHops).catch(() => undefined);
  console.log(text({ phase, prompt, notices, logs: s.logs.slice(-16), hops }));
  if (process.env.CAD_PREVIEW_CONFIRM_DIAGNOSTIC === "1" && phase === "previewing before Escape") {
    const before = await s.snap();
    await s.page.keyboard.press("Enter");
    const result = await until(() => s.snap(), scene => scene.length === 1, "Diagnostic union confirmation did not produce one object", 12_000).catch(error => ({ error: error.message }));
    console.log(text({ diagnostic: "confirmation after preview failure", before: ids(before), result, prompt: await step.allTextContents(), notices: await s.said(), hops: await s.page.evaluate(() => window.cadPreviewHops) }));
  }
  throw new Error(phase + ": " + error.message, { cause: error });
} finally {
  await s.close();
  await close();
}
