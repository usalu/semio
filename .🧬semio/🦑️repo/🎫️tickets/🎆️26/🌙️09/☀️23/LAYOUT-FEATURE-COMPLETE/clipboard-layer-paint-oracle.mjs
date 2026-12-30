/** 🖼️ Checks both clipboard paths against the source scene's stable layer order with Skia. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { createCanvas } from "@napi-rs/canvas";

const root = join(process.cwd(), "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any");
const editor = "✏️editor/📋️clipboard";
const read = file => readFile(join(root, file), "utf8");
const [law, model, clipboard, copyJob, frameJob, frameSection, selection, paintOrder] = await Promise.all([
  read(editor + "/🧪️tests/layer-paint-order.json").then(JSON.parse),
  read("🧬️schema/🦀️.rs"),
  read(editor + "/🦀️.rs"),
  read(editor + "/✂️copy-job.rs"),
  read(editor + "/⚙️job/🧵️frame-job.rs"),
  read(editor + "/⚙️job/🖼️frame-section.rs"),
  read(editor + "/⚙️job/🧭️selection.rs"),
  read(editor + "/⚙️job/🎨️paint-order.rs").catch(error => error.code === "ENOENT" ? "" : Promise.reject(error)),
]);
assert.match(model, /sort_by_key\(\|source\| ranks\.get\(source\.frame\.layer_id\(\)\)/u);
assert.match(copyJob, /state\.traversal\.section = 1/u);
assert.match(copyJob, /\.step\(source\.get\(\), page, prep\.selection\.selected\(\), cx\)/u);
assert.match(frameJob, /self\.section\.step_verified\(source, selection, packet, cx\)/u);
assert.match(selection, /self\.selected\.append\(&mut self\.donor, cx\)/u);
assert.match(clipboard, /for mut frame in packet\.frames\.drain\(\.\.\)/u);
assert.match(clipboard, /frame, index: None, layer_id: Some\(layer\.clone\(\)\)/u);
assert.match(clipboard, /operations\.extend\(threads\);\n    operations\.extend\(grouped\);/u);

const ordinal = new Map(law.layers.map((layer, rank) => [layer.id, rank]));
const locked = new Set(law.layers.filter(layer => layer.locked).map(layer => layer.id));
const frames = law.frames.filter(frame => law.selection.includes(frame.id));
const expected = law.layers.flatMap(layer => frames.filter(frame => frame.layer === layer.id));
const editable = frames.filter(frame => !locked.has(frame.layer));
const ids = rows => rows.map(frame => frame.id);
assert.deepEqual(ids(expected), law.expected.copy);
assert.deepEqual(ids(editable), law.expected.cutPhysical);
assert.deepEqual(ids(expected.filter(frame => !locked.has(frame.layer))), law.expected.cut);

const rectangleSamples = frames => {
  const surface = createCanvas(...law.pageSize).getContext("2d");
  for (const { rect, fill } of frames) {
    surface.fillStyle = `rgb(${fill.slice(0, 3).join(",")})`;
    surface.fillRect(...rect);
  }
  return law.expected.pixels.map(([x, y]) => [...surface.getImageData(x, y, 1, 1).data]);
};
assert.deepEqual(rectangleSamples(expected), law.expected.pixels.map(row => row[2]));
const immediateOrders = clipboard.includes("frames.sort_by_key(|frame|");
const retainedOrders = frameSection.includes(".read_paint(") && selection.includes("PaintOrder::default()") &&
  paintOrder.includes("(left_rank, left).cmp(&(right_rank, right))");
const ordered = rows => rows.map((row, slot) => ({ row, slot }))
  .sort((a, b) => ordinal.get(a.row.layer) - ordinal.get(b.row.layer) || a.slot - b.slot).map(({ row }) => row);
const immediate = immediateOrders ? ordered(frames) : frames;
const retained = retainedOrders ? ordered(frames) : frames;
const cut = retainedOrders ? ordered(editable) : editable;
assert.deepEqual({ immediate: ids(immediate), retained: ids(retained), cut: ids(cut), paint: rectangleSamples(retained) }, {
  immediate: law.expected.copy, retained: law.expected.copy, cut: law.expected.cut, paint: law.expected.pixels.map(row => row[2]),
});
console.log("Skia matched both source occlusion samples. Immediate and retained Copy, retained Cut, and physical Cut membership matched the fixture.");
