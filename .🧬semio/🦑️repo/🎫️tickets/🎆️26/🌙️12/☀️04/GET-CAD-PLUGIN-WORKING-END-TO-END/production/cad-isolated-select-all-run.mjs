/** 🎯️ Selection follows Shape isolation, and Show All clears its saved visibility state. */
import assert from "node:assert/strict";
import { close, session, sleep } from "./checks-lib.mjs";

const url = process.argv[2];
if (!url) throw Error("Provide the URL of the pinned CAD candidate");
const s = await session(url, undefined, { locale: "en-US" });
const box = [95, 320], background = [20, 250];
const mod = process.platform === "darwin" ? "Meta" : "Control";
const selectAll = () => s.page.keyboard.press(`${mod}+a`);
const keys = ids => [...ids].sort().join(",");
const drawn = async () => (await s.snap()).map(object => object.id);
const selected = () => s.selected();

async function expectIds(readIds, ids, label) {
  const deadline = Date.now() + 12000;
  for (;;) {
    const actual = await readIds();
    if (keys(actual) === keys(ids)) return;
    if (Date.now() >= deadline) assert.deepEqual([...actual].sort(), [...ids].sort(), label);
    await sleep(100);
  }
}

async function expectKeptShape(accepts, label) {
  const deadline = Date.now() + 15000;
  for (;;) {
    const shape = await s.page.evaluate(async () => {
      const database = "semio-window-configs";
      if (!(await indexedDB.databases()).some(entry => entry.name === database)) return null;
      const value = request => new Promise((resolve, reject) => {
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      const db = await value(indexedDB.open(database));
      try {
        const get = key => value(db.transaction("configs").objectStore("configs").get(key));
        const documents = await get("documents") ?? [];
        for (const document of documents) {
          const entries = await get(`document/${document}`) ?? [];
          const entry = entries.find(config => config.window_kind_id === "cad-play-shape");
          if (entry) return { document, window: entry.window_id, pack: Array.from(entry.envelope_pack).join(",") };
        }
        return null;
      } finally {
        db.close();
      }
    });
    if (shape && accepts(shape)) return shape;
    if (Date.now() >= deadline) assert.fail(label);
    await sleep(100);
  }
}

try {
  await s.open();
  const before = new Set(await drawn());
  await s.box(...box);
  const all = await drawn();
  const created = all.filter(id => !before.has(id));
  assert.equal(created.length, 1, "The pointer creates one test box");
  assert.ok(all.length > 1, "The example supplies objects to hide");

  await s.settle();
  await s.click(...background);
  await s.click(...box);
  await expectIds(selected, created, "The pointer selects the test box");

  const building = s.page.locator('#cad-play-building:visible [data-slot="window-engagement-overlay"]:visible');
  const buildingActions = building.locator('[data-slot="window-action-pane"]');
  if (!await buildingActions.isVisible()) await building.locator('[data-slot="window-pane-chrome-toggle"]').first().click();
  for (const action of ["Isolate", "Zoom to Selection"]) {
    const label = buildingActions.getByText(action, { exact: true }).first();
    await label.waitFor({ state: "visible", timeout: 10000 });
    const disabled = await label.evaluate(node => node.closest('[role="treeitem"]')?.getAttribute("aria-disabled"));
    assert.equal(disabled, "true", `${action} in Building excludes the Shape-only selection`);
  }
  await expectIds(selected, created, "The Shape selection stays while inspecting Building actions");
  await s.click(...box);
  await s.page.keyboard.press(`${mod}+Alt+o`);
  await expectIds(drawn, created, "Isolate leaves only the test box visible");

  await s.click(...background);
  await expectIds(selected, [], "A background click clears the selection");
  await expectIds(drawn, created, "Clearing the selection preserves isolation");
  await selectAll();
  await expectIds(selected, created, "Select All excludes all locally isolated objects");

  await s.page.keyboard.press(`${mod}+Alt+Shift+o`);
  await expectIds(drawn, all, "End Isolation restores the original drawn objects");
  await selectAll();
  await expectIds(selected, all, "Select All includes the restored visible objects");

  await s.click(...background);
  await s.click(...box);
  await expectIds(selected, created, "The pointer selects the test box again");
  await s.page.keyboard.press(`${mod}+Alt+o`);
  await expectIds(drawn, created, "Shape is isolated before reopening");
  await expectKeptShape(entry => entry.pack.length > 0, "Isolate writes a kept Shape config");
  await s.reload();
  await expectIds(drawn, created, "Reopening the same document restores Shape isolation");
  const isolated = await expectKeptShape(entry => entry.pack.length > 0, "The isolated Shape config survives reopening");
  await s.page.keyboard.press(`${mod}+Alt+a`);
  await expectIds(drawn, all, "Show All restores every object in Shape");
  await expectKeptShape(
    entry => entry.document === isolated.document && entry.window === isolated.window && entry.pack !== isolated.pack,
    "Show All updates the same saved Shape window config",
  );
  await s.reload();
  await expectIds(drawn, all, "Reopening after Show All preserves the restored visibility");
  assert.equal(await s.stopped(), null);
  console.log(`CAD isolation passed for one visible object and ${all.length} objects restored across reopening`);
} finally {
  await s.close();
  await close();
}
