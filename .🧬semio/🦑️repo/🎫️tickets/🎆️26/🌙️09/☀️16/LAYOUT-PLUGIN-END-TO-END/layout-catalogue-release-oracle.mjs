/** 🔬 Exercises real catalogue release code through the independent JSDOM event dispatcher. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const tree = join(root, "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree");
const require = createRequire(join(ticket, "🗑️generated/browser-deps/package.json"));
const { JSDOM } = require("jsdom");
const source = await Bun.file(join(tree, "🧲️drag-drop/🟦️.tsx")).text();
const marker = "export const CATALOGUE_DRAG_MIME";
assert.equal(source.split(marker).length, 2);
const catalogue = source.slice(source.indexOf(marker));
const js = new Bun.Transpiler({ loader: "tsx" }).transformSync(catalogue).replace(/^export /gm, "");
const expose = new Function("ephemeralBox", js + "\nreturn { CATALOGUE_DRAG_MIME, catalogueTreeDragController, getActiveCataloguePointerDragData };");
const { CATALOGUE_DRAG_MIME, catalogueTreeDragController, getActiveCataloguePointerDragData } = expose((_id, seed) => ({ current: seed }));
const fixture = await Bun.file(join(tree, "🧪️tests/🧫️fixtures/🧲️drag-drop/🔣️.json")).json();
const dom = new JSDOM();
try {
  const { Event, EventTarget } = dom.window;
  for (const row of fixture.palette.release) {
    const target = new EventTarget();
    const event = new Event("pointerup");
    const controller = catalogueTreeDragController();
    const payload = JSON.stringify({ id: row.name });
    let received;
    const begin = () => controller.pointerPaletteDrag.begin(payload, [CATALOGUE_DRAG_MIME]);
    const finish = () => row.cancelled ? controller.pointerPaletteDrag.cancel() : controller.onDragEnd({ pointerRelease: event });
    const receive = () => { received = getActiveCataloguePointerDragData(event)?.payload ?? null; };
    for (const listener of row.sourceFirst ? [finish, receive] : [receive, finish]) target.addEventListener("pointerup", listener);
    begin();
    target.dispatchEvent(event);
    assert.equal(received, row.receivesPayload ? payload : null, row.name);
    assert.equal(getActiveCataloguePointerDragData(), null, "active drag retires on release");
    assert.equal(getActiveCataloguePointerDragData(new Event("pointerup")), null, "different events cannot read the released payload");
  }
  console.log(fixture.palette.release.length + " JSDOM release vectors passed");
} finally {
  dom.window.close();
}
