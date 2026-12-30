import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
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
  assert.equal(layers[0].name, "crop-fixture.png", "The dropped file must name the imported layer");
  return layers[0];
};

/** ✂️ Exercises a scaled canvas crop through the file-drop and inspector interaction paths. */
export async function cropJourneyV1(draw, { locale, exportCommand }) {
  const png = await cropFixturePngV1(fixture);
  await draw.canvas.evaluate((canvas, encoded) => {
    const bytes = Uint8Array.from(atob(encoded), char => char.charCodeAt(0));
    const transfer = new DataTransfer();
    transfer.items.add(new File([bytes], "crop-fixture.png", { type: "image/png" }));
    const bounds = canvas.getBoundingClientRect(), clientX = bounds.left + bounds.width / 2, clientY = bounds.top + bounds.height / 2;
    for (const type of ["dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer, clientX, clientY }));
  }, png.toString("base64"));
  await draw.counts(1);
  const row = (await draw.layersPanel()).first();
  await row.getByText("crop-fixture.png", { exact: true }).waitFor({ timeout: 30000 });
  await row.click();
  await draw.counts(1, 1);
  const initial = await draw.saved(), before = imageLayer(initial);
  assert.equal(before.crop == null, true);
  assert.deepEqual([before.width, before.height], [fixture.width, fixture.height]);
  assert.deepEqual([before.transform.scaleX, before.transform.scaleY, before.transform.rotation, before.transform.shear], [1, 1, 0, 0], "The imported image must have an unrotated unit transform");
  await draw.key("v");
  await draw.key("Shift+1");
  await draw.inspector();
  const activate = async () => {
    const panel = await draw.inspector();
    const crop = panel.locator(':is([id="drawing-inspector.canvasCrop"], [id="panel:framework.panel.inspection/drawing-inspector.canvasCrop"])').first();
    await crop.waitFor({ state: "visible", timeout: 15000 });
    assert((await crop.innerText()).includes(locale === "de" ? "Auf der Leinwand zuschneiden" : "Crop on Canvas"));
    await crop.click();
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
  for (const [field, expected] of Object.entries({ x: 32, y: 0, width: 64, height: 64 })) near(after.crop[field], expected, 1.5, `crop.${field}`);
  near(after.width, 64, 1.5, "image width");
  near(after.height, 64, 1.5, "image height");
  near(after.transform.x, before.transform.x + 32, 1.5, "image x");
  near(after.transform.y, before.transform.y, 1.5, "image y");
  const form = await openCommandForm(draw.page, exportCommand);
  await form.arg("format").click();
  await draw.page.getByRole("option", { name: "PNG", exact: true }).click();
  const [download] = await Promise.all([draw.page.waitForEvent("download", { timeout: 120000 }), form.execute.click()]);
  assert.equal(await download.failure(), null);
  await assertRenderedCropV1(await readFile(await download.path()), fixture);
  return { paintedWidth: second.painted, crop: after.crop };
}
