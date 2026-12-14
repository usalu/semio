import assert from "node:assert/strict";
import { test } from "node:test";
import { readMapPosition, verifyImportedMapArchive } from "./map-archive-acceptance.mjs";

const savedPosition = { id: "position-1", label: "Archived position", longitude: 7.375, latitude: 50.625 };
const positionProbe = async () => savedPosition;

test("imports the exported bytes and exercises the recovered Map history", async () => {
  const calls = [];
  const bytes = Buffer.from([1, 2, 3]);
  let reads = 0;
  const page = {
    waitForEvent: async (name) => { assert.equal(name, "filechooser"); return { setFiles: async (file) => calls.push(["files", file]) }; },
    waitForFunction: async (_fn, options) => { assert.equal(options.originalSession, "old-session"); return { jsonValue: async () => "new-session", dispose: async () => {} }; },
    locator: (selector) => ({ evaluateAll: async () => ++reads === 1 ? ["old-session"] : ["new-session"], waitFor: async () => calls.push(["surface", selector]) }),
  };
  const result = await verifyImportedMapArchive({ page, action: { click: async () => calls.push(["import"]) }, originalSession: "old-session", filename: "map.semio-archive", bytes, positions: 4, previousPositionId: "previous-position", inspectPreviousPosition: async () => ({ id: "previous-position" }), expectedPosition: savedPosition, inspectPosition: positionProbe, inspectMap: async () => calls.push(["inspect"]), waitForPositions: async count => calls.push(["positions", count]), history: async () => ({ actionIds: Array(8).fill("shell.panelToggle"), canUndo: true }), replay: async (action, keys) => calls.push([action, keys]), modifier: "Control" });
  assert.deepEqual(calls, [["import"], ["files", { name: "map.semio-archive", mimeType: "application/octet-stream", buffer: bytes }], ["surface", '[data-surface-app-id="s.gis.gismap@1/*#editor"][data-surface-role="editor"][data-surface-session-instance-id="new-session"]'], ["inspect"], ["positions", 4], ["undo", "Control+z"], ["positions", 3], ["redo", "Control+Shift+z"], ["positions", 4]]);
  assert.equal(result.session, "new-session");
  assert.deepEqual(result.position, savedPosition);
});

test("accepts an Undo to zero positions and checks the exact Redo", async () => {
  let reads = 0;
  const counts = [];
  const page = {
    locator: () => ({ evaluateAll: async () => ++reads === 1 ? ["old"] : ["new"], waitFor: async () => {} }),
    waitForEvent: async () => ({ setFiles: async () => {} }),
    waitForFunction: async () => ({ jsonValue: async () => "new", dispose: async () => {} }),
  };
  let inspections = 0;
  const result = await verifyImportedMapArchive({
    page, action: { click: async () => {} }, originalSession: "old", filename: "map.semio-archive",
    bytes: Buffer.from([1]), positions: 1, expectedPosition: savedPosition,
    inspectPosition: async () => { inspections++; return savedPosition; }, inspectMap: async () => {},
    waitForPositions: async count => counts.push(count), history: async () => ({ canUndo: true, actionIds: [] }),
    replay: async () => {}, modifier: "Control",
  });
  assert.deepEqual(counts, [1, 0, 1]);
  assert.equal(inspections, 2);
  assert.equal(result.redo, true);
});

test("refuses an archive whose Undo fails to remove the restored feature", async () => {
  let reads = 0;
  const page = {
    locator: () => ({ evaluateAll: async () => ++reads === 1 ? ["old"] : ["new"], waitFor: async () => {} }),
    waitForEvent: async () => ({ setFiles: async () => {} }),
    waitForFunction: async () => ({ jsonValue: async () => "new", dispose: async () => {} }),
  };
  await assert.rejects(verifyImportedMapArchive({ page, action: { click: async () => {} }, originalSession: "old", filename: "map.semio-archive", bytes: Buffer.from([1]), positions: 1, expectedPosition: savedPosition, inspectPosition: positionProbe, inspectMap: async () => {}, waitForPositions: async count => assert.equal(count, 1, "The restored feature is still present"), history: async () => ({ actionIds: ["addFeature"], canUndo: true }), replay: async () => {}, modifier: "Control" }), /restored feature is still present/);
});

test("refuses to inspect the original session when import does not own the canvas", async () => {
  let reads = 0;
  let inspected = false;
  const page = {
    locator: () => ({ evaluateAll: async () => { reads++; return ["old"]; }, waitFor: async () => {} }),
    waitForEvent: async () => ({ setFiles: async () => {} }),
    waitForFunction: async () => ({ jsonValue: async () => "new", dispose: async () => {} }),
  };
  await assert.rejects(verifyImportedMapArchive({ page, action: { click: async () => {} }, originalSession: "old", filename: "map.semio-archive", bytes: Buffer.from([1]), positions: 1, expectedPosition: savedPosition, inspectPosition: positionProbe, inspectMap: async () => { inspected = true; }, waitForPositions: async () => {}, history: async () => ({ actionIds: ["addFeature"], canUndo: true }), replay: async () => {}, modifier: "Control" }), /Imported Map must own the visible canvas/);
  assert.equal(inspected, false);
  assert(reads >= 2);
});

test("refuses a focus change during inspection before reading history", async () => {
  let visible = "new";
  let reads = 0;
  let historyRead = false;
  const page = {
    locator: () => ({ evaluateAll: async () => ++reads === 1 ? ["old"] : [visible], waitFor: async () => {} }),
    waitForEvent: async () => ({ setFiles: async () => {} }),
    waitForFunction: async () => ({ jsonValue: async () => "new", dispose: async () => {} }),
  };
  await assert.rejects(verifyImportedMapArchive({ page, action: { click: async () => {} }, originalSession: "old", filename: "map.semio-archive", bytes: Buffer.from([1]), positions: 1, expectedPosition: savedPosition, inspectPosition: positionProbe, inspectMap: async () => { visible = "old"; }, waitForPositions: async () => {}, history: async () => { historyRead = true; return { actionIds: ["addFeature"], canUndo: true }; }, replay: async () => {}, modifier: "Control" }), /Imported Map must own the visible canvas/);
  assert.equal(historyRead, false);
});

test("refuses an unrelated Undo even when the position count decreases", async () => {
  let reads = 0;
  let redone = false;
  const page = {
    locator: () => ({ evaluateAll: async () => ++reads === 1 ? ["old"] : ["new"], waitFor: async () => {} }),
    waitForEvent: async () => ({ setFiles: async () => {} }),
    waitForFunction: async () => ({ jsonValue: async () => "new", dispose: async () => {} }),
  };
  await assert.rejects(verifyImportedMapArchive({
    page, action: { click: async () => {} }, originalSession: "old", filename: "map.semio-archive",
    bytes: Buffer.from([1]), positions: 4, previousPositionId: "previous-position",
    inspectPreviousPosition: async () => ({ id: savedPosition.id }), expectedPosition: savedPosition,
    inspectPosition: positionProbe, inspectMap: async () => {}, waitForPositions: async () => {},
    history: async () => ({ actionIds: Array(8).fill("shell.panelToggle"), canUndo: true }),
    replay: async action => { if (action === "redo") redone = true; }, modifier: "Control",
  }), /Undo must remove the authored position/);
  assert.equal(redone, false);
});

test("refuses incorrect position coordinates in the imported editor", async () => {
  let reads = 0;
  let replayed = false;
  const page = {
    locator: () => ({ evaluateAll: async () => ++reads === 1 ? ["old"] : ["new"], waitFor: async () => {} }),
    waitForEvent: async () => ({ setFiles: async () => {} }),
    waitForFunction: async () => ({ jsonValue: async () => "new", dispose: async () => {} }),
  };
  const expectedPosition = { id: "position-1", label: "Archived position", longitude: 7.375, latitude: 50.625 };
  await assert.rejects(verifyImportedMapArchive({
    page, action: { click: async () => {} }, originalSession: "old", filename: "map.semio-archive",
    bytes: Buffer.from([1]), positions: 1, expectedPosition,
    inspectPosition: async () => ({ ...expectedPosition, latitude: 50.5 }),
    inspectMap: async () => {}, waitForPositions: async () => {},
    history: async () => ({ actionIds: ["addFeature"], canUndo: true }),
    replay: async () => { replayed = true; }, modifier: "Control",
  }), /restore the exact position/);
  assert.equal(replayed, false);
});

test("materializes the appended position in a virtualized Artifact tree", async () => {
  let scrolled = false;
  let selected = false;
  const waitFor = async () => {};
  const target = {
    or: () => ({ first: () => ({ waitFor }) }),
    waitFor: async () => assert(scrolled, "Scroll the virtual tail before selecting its last position"),
    getAttribute: async name => name === "id" ? savedPosition.id : "false",
    click: async () => { selected = true; },
  };
  const spacer = {
    count: async () => Number(!scrolled),
    evaluate: async visit => visit({ scrollIntoView: options => { assert.equal(options.block, "end"); scrolled = true; } }),
  };
  const list = {
    waitFor,
    getAttribute: async name => { assert.equal(name, "data-tree-window-total"); return "153"; },
    locator: selector => {
      if (selector.includes('aria-posinset="153"')) return target;
      if (selector.includes('data-tree-window-spacer="trailing"')) return spacer;
      return { nth: () => ({}) };
    },
  };
  const values = { label: savedPosition.label, longitude: "7.375", latitude: "50.625" };
  const shell = {
    getByRole: () => ({ waitFor, getAttribute: async () => "true" }),
    locator: selector => {
      if (selector.includes('gis2d-play-inspector.feature.')) return { innerText: async () => values[selector.match(/feature\.([a-z]+)"/)[1]] };
      if (selector.includes('tree-item-content')) return list;
      return { waitFor, getAttribute: async () => "true" };
    },
  };
  const page = { waitForFunction: async (_fn, options) => { assert(selected); assert.equal(options.id, savedPosition.id); } };
  assert.deepEqual(await readMapPosition({ shell, ordinal: 153 }), { id: savedPosition.id });
  assert.equal(selected, false, "Reading the baseline ID must not select or inspect that feature");
  const value = await readMapPosition({ page, shell, inspectMap: async () => assert(selected), ordinal: 153 });
  assert.deepEqual(value, savedPosition);
});
