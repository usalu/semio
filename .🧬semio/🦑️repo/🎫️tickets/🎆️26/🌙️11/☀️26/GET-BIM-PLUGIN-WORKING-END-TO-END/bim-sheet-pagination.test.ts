import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import { test } from "bun:test";
import vectors from "./bim-sheet-pagination.vectors.json";
import { BROWSER_SUITE_FILES_V1, assertBrowserSuiteDependenciesV1 } from "./bim-browser-suite.mjs";
import { sheetPaginationScopeFilesV1 } from "./bim-sheet-pagination-proof.ts";
import { sheetPaginationFixtureV1, verifySheetPaginationSnapshotV1 } from "./bim-sheet-pagination-fixture.ts";

const house = {
  sheets: { "sh-plans": {paper:{Iso:{size:"A2"}},orientation:"Landscape"}, "sh-sections": {} },
  views: { "v-plan-st-ground": {kind:"Plan",storey:"st-ground"} },
  viewports: { "vp-plans-plan-st-ground": {
    sheet:"sh-plans",view:"v-plan-st-ground",scale:100,position:{x:143.70000000000002,y:20},
    crop:{min:{x:-0.185,y:-5.385},max:{x:10.185,y:8.185}}
  } },
  text_notes: { "note-g-site": {text:"Check the plinth level on site"} },
};

test("Sheet fixture fills three exact pages and excludes a viewport on a different Sheet", () => {
  const { model, orderedIds, pageSize } = sheetPaginationFixtureV1(house);
  assert.equal(orderedIds.length, vectors.count);
  assert.equal(pageSize, vectors.pageSize);
  assert.deepEqual(Object.keys(house.viewports), ["vp-plans-plan-st-ground"]);
  assert.equal(model.viewports[vectors.otherViewport]?.sheet, vectors.otherSheet);
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE viewport(id TEXT PRIMARY KEY, sheet TEXT, x REAL, y REAL, UNIQUE(sheet,x,y))");
    const insert = db.query("INSERT INTO viewport VALUES (?, ?, ?, ?)");
    for (const [id, row] of Object.entries(model.viewports)) insert.run(id, row.sheet, row.position.x, row.position.y);
    const query = db.query<{id:string},[string,number,number]>("SELECT id FROM viewport WHERE sheet=? ORDER BY id COLLATE BINARY LIMIT ? OFFSET ?");
    const pages = vectors.pageCounts.map((_, index) => query.all(vectors.sheet, pageSize, index * pageSize).map(row => row.id));
    assert.deepEqual(pages.map(page => page.length), vectors.pageCounts);
    assert.deepEqual(pages.map(page => page[0]), vectors.pageFirst);
    assert.deepEqual(pages.map(page => page.at(-1)), vectors.pageLast);
    assert.deepEqual(pages.flat(), orderedIds);
  } finally { db.close(); }
});

test("Native model audit rejects altered viewport membership and geometry", () => {
  const fixture = sheetPaginationFixtureV1(house);
  assert.deepEqual(verifySheetPaginationSnapshotV1(fixture.model, fixture), fixture.orderedIds);
  const wrong = structuredClone(fixture.model);
  wrong.viewports[fixture.orderedIds[0]!]!.sheet = vectors.otherSheet;
  assert.throws(() => verifySheetPaginationSnapshotV1(wrong, fixture), /sheet/u);
  const moved = structuredClone(fixture.model);
  moved.viewports[fixture.orderedIds.at(-1)!]!.position.x += 1;
  assert.throws(() => verifySheetPaginationSnapshotV1(moved, fixture), /position/u);
  const missing = structuredClone(fixture.model);
  delete missing.viewports[fixture.orderedIds[0]!];
  assert.throws(() => verifySheetPaginationSnapshotV1(missing, fixture), /viewport identities/u);
});

test("Sheet browser proof captures all authored runtime dependencies", () => {
  const files = sheetPaginationScopeFilesV1;
  const known = [...BROWSER_SUITE_FILES_V1, ...files];
  assert.equal(new Set(known).size, known.length);
  const inputs = files.map(path => ({path, bytes:readFileSync(join(import.meta.dirname,path))}));
  assertBrowserSuiteDependenciesV1(inputs, known);
});
