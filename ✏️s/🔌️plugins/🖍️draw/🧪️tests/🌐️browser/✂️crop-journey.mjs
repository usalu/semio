import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { canvasPixelsV1 } from "./📷️canvas-picture.mjs";
import { openCommandForm } from "./🎛️commands.mjs";
import { assertRenderedCropV1, cropFixturePngV1, cropFrameV1, cropPointerV1, cropLeftSampleV1 } from "./✂️crop-pixels.mjs";
import fixture from "./✂️crop-pixels.json" with { type: "json" };

const near = (actual, expected, tolerance, label) => assert(Math.abs(actual - expected) <= tolerance, `${label}: expected ${expected}, got ${actual}`);
const waitPicture = async (canvas, predicate) => {
  for (let attempt = 0; attempt < 80; attempt++) {
    const picture = await canvasPixelsV1(canvas);
    if (await predicate(picture)) return picture;
    await delay(150);
  }
  throw Error("The crop preview did not reach the expected picture");
};
const stable = async canvas => {
  let previous;
  return waitPicture(canvas, picture => { const same = previous?.equals(picture); previous = picture; return same; });
};
const imageLayer = document => {
  const layers = JSON.parse(document).layers.filter(layer => layer.kind === "image");
  assert.equal(layers.length, 1, "Exactly one imported image is required");
  assert.match(layers[0].name, /^crop-fixture(?:\.png)?$/, "The input file must name the imported layer");
  return layers[0];
};

async function placeFixture(draw, png, input, locale, exportCommand, output) {
  if (input === "picker") {
    const form = await openCommandForm(draw.page, { ...exportCommand, category: "document", command: "addLayer" });
    await form.arg("kind").click();
    await draw.page.getByRole("option", { name: locale === "de" ? "Bild" : "Image", exact: true }).click();
    const [chooser] = await Promise.all([draw.page.waitForEvent("filechooser", { timeout: 30000 }), form.execute.click()]);
    await chooser.setFiles({ name: "crop-fixture.png", mimeType: "image/png", buffer: png });
    return;
  }
  await draw.counts(0);
  const surface = await draw.canvas.boundingBox();
  assert(surface, "The drawing canvas must be visible");
  const x = surface.x + surface.width / 2, y = surface.y + surface.height / 2;
  await draw.page.waitForFunction(({ x, y }) => {
    const target = document.elementFromPoint(x, y);
    return target?.matches('canvas') && target.closest('[data-surface-role="editor"] [data-drawing-surface]');
  }, { x, y }, { timeout: 10000 });
  const directory = await mkdtemp(join(output, "drag-"));
  const path = join(directory, "crop-fixture.png");
  try {
    await writeFile(path, png);
    const session = await draw.page.context().newCDPSession(draw.page);
    try {
      const data = { items: [], files: [path], dragOperationsMask: 1 };
      for (const type of ["dragEnter", "dragOver", "drop"]) {
        await session.send("Input.dispatchDragEvent", { type, x, y, data });
      }
    } finally { await session.detach(); }
    await draw.counts(1);
  } finally { await rm(directory, { recursive: true, force: true }); }
}

/** ✂️ Exercises a scaled canvas crop through the file-input and inspector interaction paths. */
export async function cropJourneyV1(draw, { locale, exportCommand, output, input = "drop", settle, reload }) {
  const png = await cropFixturePngV1(fixture);
  await placeFixture(draw, png, input, locale, exportCommand, output);
  if (input === "picker") await draw.counts(1);
  const initial = await draw.saved(), before = imageLayer(initial);
  const row = (await draw.layersPanel()).first();
  await row.getByText(before.name, { exact: true }).waitFor({ timeout: 30000 });
  await row.click();
  await draw.counts(1, 1);
  assert.equal(before.crop == null, true);
  assert.deepEqual([before.width, before.height], [fixture.width, fixture.height]);
  assert.deepEqual([before.transform.scaleX, before.transform.scaleY, before.transform.rotation, before.transform.shear], [1, 1, 0, 0], "The imported image must have an unrotated unit transform");
  await draw.key("v");
  await draw.key("Shift+1");
  await draw.inspector();
  const activate = async () => {
    const panel = await draw.inspector();
    const crop = panel.locator(':is([id="drawing-inspector.canvasCrop"], [id="panel:framework.panel.inspection/drawing-inspector.canvasCrop"])').first();
    const name = locale === "de" ? "Auf der Leinwand zuschneiden" : "Crop on Canvas";
    await crop.getByRole("button", { name, exact: true }).click({ timeout: 15000 });
  };
  const calibrated = async () => {
    let last;
    for (let attempt = 0; attempt < 80; attempt++) {
      try {
        const frame = await cropFrameV1(await canvasPixelsV1(draw.canvas), fixture);
        const box = await draw.canvas.boundingBox();
        assert(box && frame.right - frame.left + 1 > fixture.width * 2, "Zoom-to-fit must yield a scaled visible image");
        return { ...cropPointerV1(frame, box), frame };
      } catch (error) { last = error; await delay(150); }
    }
    throw last;
  };
  const begin = async point => {
    await draw.page.mouse.move(point.x, point.y);
    const hit = ({ x, y }) => {
      const surface = document.elementFromPoint(x, y)?.closest("[data-drawing-surface]");
      return { surface: surface?.getAttribute("data-surface-id"), cursor: surface ? getComputedStyle(surface).cursor : null };
    };
    assert((await draw.page.evaluate(hit, point)).surface, "The crop handle must be on the drawing surface");
    await draw.page.waitForFunction(({ x, y }) => {
      const surface = document.elementFromPoint(x, y)?.closest("[data-drawing-surface]");
      return surface !== null && surface !== undefined && getComputedStyle(surface).cursor === "ew-resize";
    }, point, { timeout: 5000 }).catch(async cause => {
      const state = await draw.page.evaluate(hit, point);
      throw new Error(`The left crop handle must own the horizontal resize cursor: ${JSON.stringify(state)}`, { cause });
    });
    await draw.page.mouse.down();
    await draw.page.mouse.move(point.x + point.delta, point.y, { steps: 12 });
  };
  await activate();
  const first = await calibrated();
  await draw.page.mouse.move(2, 2);
  const preview = await stable(draw.canvas);
  assert(await cropLeftSampleV1(preview, first.frame, fixture), "The uncropped preview must retain the left tile");
  try {
    await begin(first);
    await waitPicture(draw.canvas, async picture => !(await cropLeftSampleV1(picture, first.frame, fixture)));
    await draw.page.evaluate(() => window.dispatchEvent(new Event("blur")));
  } finally { await draw.page.mouse.up(); }
  await draw.page.mouse.move(2, 2);
  await waitPicture(draw.canvas, picture => picture.equals(preview));
  await draw.key("Escape");
  assert.equal(await draw.saved(), initial, "An interrupted crop must leave the document unchanged");
  await activate();
  const second = await calibrated();
  try { await begin(second); } finally { await draw.page.mouse.up(); }
  await draw.key("Enter");
  const committed = await draw.saved(), after = imageLayer(committed);
  assert(after.crop, "A committed crop must name its source rectangle");
  for (const [field, expected] of Object.entries({ x: 32, y: 0, width: 64, height: 64 })) near(after.crop[field], expected, fixture.cropGeometryTolerance, `crop.${field}`);
  near(after.width, 64, fixture.cropGeometryTolerance, "image width");
  near(after.height, 64, fixture.cropGeometryTolerance, "image height");
  near(after.transform.x, before.transform.x + 32, fixture.cropGeometryTolerance, "image x");
  near(after.transform.y, before.transform.y, fixture.cropGeometryTolerance, "image y");
  const form = await openCommandForm(draw.page, exportCommand);
  await form.arg("format").click();
  await draw.page.getByRole("option", { name: "PNG", exact: true }).click();
  const [download] = await Promise.all([draw.page.waitForEvent("download", { timeout: 120000 }), form.execute.click()]);
  assert.equal(await download.failure(), null);
  await assertRenderedCropV1(await readFile(await download.path()), fixture);
  await draw.key("ControlOrMeta+z");
  const undone = imageLayer(await draw.saved());
  assert.deepEqual(undone, before, "Undo must restore the exact original picture geometry and source");
  await draw.key("ControlOrMeta+Shift+z");
  assert.deepEqual(imageLayer(await draw.saved()), after, "Redo must restore the exact crop");
  if (settle && reload) {
    await settle();
    await reload();
    await draw.counts(1);
    assert.deepEqual(imageLayer(await draw.saved()), after, "Reopening must retain the crop and source identity");
  }
  return { paintedWidth: second.painted, crop: after.crop, input, reopened: Boolean(settle && reload) };
}
