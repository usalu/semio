/** 🖼️ Replays the live append and thread dependency policy, then paints its visible order with Skia. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { createCanvas } from "@napi-rs/canvas";

const source = join(process.cwd(), "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any");
const read = file => readFile(join(source, file), "utf8");
const [law, duplicate, createFrame, scene, gesture, dispatch] = await Promise.all([
  read("✏️editor/🎮️commands/👯️duplicate-selection/🧪️tests/paint-order.json").then(JSON.parse),
  read("✏️editor/🎮️commands/👯️duplicate-selection/🦀️.rs"),
  read("🧬️schema/🧬️mutations/➕create-frame/🦀️.rs"),
  read("✏️editor/⚙️engine/🎬️scene/🧩️assemble-display-list/🦀️.rs"),
  read("✏️editor/🖼️canvas/🖐️gesture/🦀️.rs"),
  read("✏️editor/🧵️retained-command-factories/🦀️.rs"),
]);
assert.match(duplicate, /for \(position, earlier\) in copy_schedule\(&pending\)/u);
assert.match(duplicate, /let index = page\.frames\.len\(\) \+ earlier;/u);
assert.match(duplicate, /CreateFrame \{ page_id:[^\n]*?index: Some\(index\)/u);
assert.match(createFrame, /payload\.index\.unwrap_or\(page\.frames\.len\(\)\)/u);
assert.match(scene, /for item in resolved \{[\s\S]*?let stack = next_stack;[\s\S]*?run\.stack = stack;/u);
assert.match(gesture, /duplicate_selection::apply\(context\.document, &gesture\.targets, None, mint\)/u);
assert.match(dispatch, /duplicate_selection::apply\(doc\.snapshot, selected,/u);

const offset = Number(duplicate.match(/pub const OFFSET: f64 = ([0-9.]+);/u)?.[1]);
assert.ok(Number.isFinite(offset));
const byId = new Map(law.frames.map(frame => [frame.id, frame]));
const copyOrder = ({ originalPaintOrder, selected, frames }) => {
  const frameById = new Map(frames.map(frame => [frame.id, frame]));
  const pending = originalPaintOrder.filter(id => selected.includes(id))
    .map((id, rank) => ({ ...frameById.get(id), rank }));
  const copied = [];
  while (pending.length) {
    const pos = pending.findIndex(frame => !pending.some(held => held.id === frame.next));
    assert.ok(pos >= 0);
    const [frame] = pending.splice(pos, 1);
    const index = frame.rank - pos;
    copied.splice(index, 0, frame.id);
  }
  return copied;
};
const verifier = fileURLToPath(new URL("./layout-duplicate-schedule.mjs", import.meta.url));
const output = execFileSync("repo", ["tools", "exec", "--light", "--language=en", "bun", "--", verifier, "--paint-order"], {encoding:"utf8"});
const line = output.split(/\r?\n/u).find(row => row.startsWith('{"paintSchedule":'));
assert.ok(line, "Rust schedule receipt is required");
const selected = law.originalPaintOrder.filter(id => law.selected.includes(id));
const observed = [];
for (const [source, earlier] of JSON.parse(line).paintSchedule) observed.splice(earlier, 0, selected[source]);
const draw = ids => {
  const paint = createCanvas(...law.viewport).getContext("2d");
  paint.fillStyle = "white";
  paint.fillRect(0, 0, ...law.viewport);
  for (const id of law.originalPaintOrder) {
    const frame = byId.get(id);
    paint.fillStyle = frame.paint;
    paint.fillRect(...frame.ink);
  }
  for (const id of ids) {
    const frame = byId.get(id);
    const [x, y, width, height] = frame.ink;
    paint.fillStyle = frame.paint;
    paint.fillRect(x + offset, y + offset, width, height);
  }
  return [...paint.getImageData(...law.expected.copyInkSample, 1, 1).data];
};
const copyIds = ids => ids.map(id => id + "-copy");
const observedPixel = draw(observed);
const expectedPixel = draw(law.originalPaintOrder);
assert.deepEqual(expectedPixel, law.expected.coveredInk);
if (process.argv.includes("--characterize")) {
  assert.notDeepEqual(copyIds(observed), law.expected.copyPaintOrder);
  assert.notDeepEqual(observedPixel, expectedPixel);
  console.log(JSON.stringify({ observedOrder: copyIds(observed), expectedOrder: law.expected.copyPaintOrder, observedPixel, expectedPixel }));
} else {
  assert.deepEqual({ order: copyIds(observed), pixel: observedPixel }, { order: law.expected.copyPaintOrder, pixel: expectedPixel });
  const permutations = ids => ids.length === 0 ? [[]] : ids.flatMap(id =>
    permutations(ids.filter(held => held !== id)).map(rest => [id, ...rest]));
  const chain = [{ id: "a", next: "c" }, { id: "b", next: null }, { id: "c", next: null }, { id: "d", next: "b" }];
  let cases = 0;
  for (const originalPaintOrder of permutations(chain.map(frame => frame.id))) {
    for (let mask = 1; mask < 1 << chain.length; mask++) {
      const selected = chain.filter((_, position) => mask & (1 << position)).map(frame => frame.id);
      assert.deepEqual(copyOrder({ originalPaintOrder, selected, frames: chain }), originalPaintOrder.filter(id => selected.includes(id)));
      cases += 1;
    }
  }
  console.log(`Skia verified covered ink and source z-order. ${cases} duplicate selections preserved relative paint order.`);
}
