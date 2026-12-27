import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
import { actionsToggleSelector, artifactObjectRowSelector, artifactRowSelector, controlPointerHits, foldClearedArtifact, interactiveInRow, jsonExportSelector, objectMaterialSelector, planePickHit, selectChoiceSelector, treeRowPoint } from "./cad-materials-plane-ui.mjs";

const fixture = readFileSync(new URL("./cad-materials-plane-ui.html", import.meta.url), "utf8");

test("the Shape fold and JSON export use the exact public control identities", () => {
  const { document } = new JSDOM(fixture).window;
  const shape = document.getElementById("cad-play-shape");
  expect([...shape.querySelectorAll(actionsToggleSelector)]).toEqual([document.getElementById("shape-actions")]);
  expect(shape.querySelector(actionsToggleSelector).textContent).toBe("");
  expect([...shape.querySelectorAll(jsonExportSelector)]).toEqual([document.getElementById("catalogue.saveCurrent.json")]);
});

test("Artifact locates two authored IDs even when visible labels repeat", () => {
  const { document } = new JSDOM(fixture).window;
  for (const id of ["cad-layer:layer-walls", "cad-plane:plane-1"]) {
    const row = document.getElementById(`panel:framework.panel.artifact/${id}`);
    expect([...document.querySelectorAll(artifactRowSelector(id))]).toEqual([row]);
    expect(row.querySelector("span").hidden).toBe(true);
  }
});

test("the new Box selection uses its raw object key in Artifact across window paths", () => {
  const { document } = new JSDOM(fixture).window;
  const id = "panel:framework.panel.artifact/cad-play-document.shape/object-new-box";
  expect([...document.querySelectorAll(artifactObjectRowSelector("object-new-box"))]).toEqual([document.getElementById(id)]);
});

test("the Steel choice belongs to the material combobox's own list and authored value", () => {
  const { document } = new JSDOM(fixture).window;
  const trigger = document.querySelector(objectMaterialSelector);
  expect(trigger).toBe(document.getElementById("object-material"));
  const listId = trigger.getAttribute("aria-controls");
  expect([...document.querySelectorAll(selectChoiceSelector(listId, "steel"))]).toEqual([document.getElementById("object-steel")]);
});

test("a trusted row coordinate skips nested actions and unrelated hits", () => {
  const { document } = new JSDOM(fixture).window;
  const row = document.getElementById("panel:framework.panel.artifact/cad-layer:layer-walls");
  row.getBoundingClientRect = () => ({ left: 100, top: 50, width: 100, height: 20 });
  const surface = document.getElementById("walls-row-surface");
  const lockIcon = document.querySelector("#layer-lock svg");
  document.elementFromPoint = x => x === 135 ? lockIcon : x === 155 ? surface : document.body;
  expect(treeRowPoint(row, interactiveInRow)).toEqual({ x: 155, y: 60 });
  document.elementFromPoint = () => lockIcon;
  expect(treeRowPoint(row, interactiveInRow)).toBeNull();
});

test("plane picking accepts the Three event wrapper and rejects chrome or a different viewport", () => {
  const { document } = new JSDOM(fixture, { pretendToBeVisual: true }).window;
  const host = document.getElementById("shape-viewport");
  host.getBoundingClientRect = () => ({ left: 20, top: 30, width: 100, height: 100 });
  const wrapper = document.getElementById("shape-canvas-events");
  const button = document.getElementById("xy-plane");
  const other = document.getElementById("other-viewport");
  document.elementFromPoint = x => x === 40 ? button : x === 60 ? other : wrapper;
  const { point, hits } = planePickHit(host, [[0.2, 0.6], [0.4, 0.6], [0.6, 0.6], [1.01, 0.6]]);
  expect(point).toEqual({ x: 80, y: 90, target: "DIV", slot: null });
  expect(hits.map(hit => [hit.inside, hit.control, hit.eligible])).toEqual([
    [true, true, false], [false, false, false], [true, false, true], [false, false, false],
  ]);
});

test("fold diagnostics identify the top chrome element over a visible button", () => {
  const { document } = new JSDOM(fixture, { pretendToBeVisual: true }).window;
  const fold = document.getElementById("shape-actions");
  const chrome = document.getElementById("dock-chrome");
  const chromeHit = document.getElementById("dock-hit");
  const host = document.getElementById("shape-window-body");
  const icon = fold.querySelector("svg");
  fold.getBoundingClientRect = () => ({ left: 100, top: 50, width: 40, height: 20 });
  host.getBoundingClientRect = () => ({ left: 100, top: 50, width: 200, height: 250 });
  chrome.getBoundingClientRect = () => ({ left: 90, top: 30, width: 90, height: 160 });
  document.elementsFromPoint = x => x === 120 ? [chromeHit, chrome, fold] : [icon, fold];
  const { hits, geometry } = controlPointerHits(fold);
  expect(hits[0].point).toEqual({ x: 120, y: 60 });
  expect(hits[0].stack.map(item => [item.id, item.slot, item.ownsHit])).toEqual([
    ["dock-hit", "tree-row", false], ["dock-chrome", "panel", false], ["shape-actions", "window-pane-chrome-toggle", true],
  ]);
  expect(hits[0].stack[0].pointerEvents).toBe("auto");
  expect(hits[1].stack[0].ownsHit).toBeTrue();
  expect(geometry.host.bounds).toEqual({ left: 100, top: 50, width: 200, height: 250 });
  expect(geometry.overlay.reserves).toEqual({ inline: "12", block: null });
  expect(geometry.blockers[0].panel).toMatchObject({
    id: "dock-chrome", anchor: "top-left", activeTab: "framework.panel.artifact",
    bounds: { left: 90, top: 30, width: 90, height: 160 },
  });
  expect(geometry.blockers[0].owners.slice(0, 2).map(item => item.id)).toEqual(["dock-hit", "dock-chrome"]);
  expect(geometry.blockers[0].sharesShell).toBeTrue();
  expect(geometry.docks.map(dock => dock.id)).toEqual(["dock-chrome"]);
  expect(geometry.bands.map(band => [band.id, band.edge])).toEqual([["top-band", "start"]]);
});

test("strict fold evidence requires a completed pointer open with Artifact visible", () => {
  const attempts = [
    { artifactOpen: false, route: "pointer", expanded: true },
    { artifactOpen: true, route: "keyboard", expanded: true },
    { artifactOpen: true, route: "pointer", expanded: false },
  ];
  expect(foldClearedArtifact(attempts)).toBeFalse();
  expect(foldClearedArtifact([...attempts, { artifactOpen: true, route: "pointer", expanded: true }])).toBeTrue();
});

test("fold diagnostics distinguish a sibling toggle from its wider pane wrapper", () => {
  const { document } = new JSDOM(fixture, { pretendToBeVisual: true }).window;
  const fold = document.getElementById("shape-actions");
  const search = document.getElementById("shape-search");
  const toggle = document.getElementById("shape-search-toggle");
  fold.getBoundingClientRect = () => ({ left: 311, top: 57, width: 74, height: 24 });
  search.getBoundingClientRect = () => ({ left: 150, top: 57, width: 400, height: 24 });
  toggle.getBoundingClientRect = () => ({ left: 309, top: 57, width: 82, height: 24 });
  document.elementsFromPoint = () => [toggle, search, fold];
  const [blocker] = controlPointerHits(fold).geometry.blockers;
  expect(blocker.peerToggle.bounds.width).toBe(82);
  expect(blocker.peerPane.bounds.width).toBe(400);
});
