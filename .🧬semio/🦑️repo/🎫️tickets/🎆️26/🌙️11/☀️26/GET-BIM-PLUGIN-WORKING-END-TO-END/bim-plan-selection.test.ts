import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { canvas2dFoldedLayersJson, canvas2dLayerRecords } from "@semio-tech/framework";
import vectors from "./bim-plan-selection.vectors.json";

const navigation = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧭️navigation/🟦️.ts";
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
const digest = (data: string | Buffer) => createHash("sha256").update(data).digest("hex");
const bytes = (hash: string) => {
  const value = readFileSync(join(generated, "sheet-objects", hash), "utf8");
  expect(digest(value)).toBe(hash);
  return value;
};
const liveSource = readFileSync(navigation, "utf8");

function load(source: string) {
  const tree = ts.createSourceFile(navigation, source, ts.ScriptTarget.Latest, true);
  const names = ["canvasSelectedIdsV1", "layerPoints", "canvasContentBoundsV1"];
  const code = names.map(name => {
    const node = tree.statements.find(row => ts.isFunctionDeclaration(row) && row.name?.text === name);
    if (!node) throw Error("Missing " + name);
    return node.getText(tree).replace(/^export /, "");
  }).join("\n");
  return new Function(new Bun.Transpiler({ loader: "ts" }).transformSync(code) + ";return {canvasSelectedIdsV1, canvasContentBoundsV1}")();
}

function assertSelection(source: string) {
  const nav = load(source);
  expect([...nav.canvasSelectedIdsV1(vectors.layers)]).toEqual(vectors.selected);
  expect(nav.canvasContentBoundsV1(vectors.layers, new Set(["wall"]))).toEqual(vectors.wallBounds);
  expect(nav.canvasContentBoundsV1(vectors.layers, new Set(vectors.selected))).toEqual(vectors.allSelectedBounds);
  expect(nav.canvasContentBoundsV1(vectors.layers, new Set(["missing"]))).toBeNull();
}

function assertImageBounds(source: string) {
  const { layers, bounds } = vectors.imageSelection;
  const { image, transform } = layers[0]!;
  if (!image || !transform) throw Error("Missing image and transform");
  using db = new Database(":memory:");
  const oracle = db.query("WITH corners(x,y) AS (VALUES(0,0),(?1,0),(0,?2),(?1,?2)) SELECT min(?3*x+?5*y+?7) AS left, min(?4*x+?6*y+?8) AS bottom, max(?3*x+?5*y+?7) AS right, max(?4*x+?6*y+?8) AS top FROM corners");
  expect(Object.values(oracle.get(image.width, image.height, ...transform) as object)).toEqual(bounds);
  expect(load(source).canvasContentBoundsV1(layers, new Set(["drawing"]))).toEqual(bounds);
}

test("live Plan selection fits constituent paths by model element", () => assertSelection(liveSource));

test("live Plan selection fits transformed image corners and excludes hidden or screen-space layers", () => assertImageBounds(liveSource));

test("retained overlay folding keeps composite selection available to the host", () => {
  const nav = load(liveSource);
  const base = JSON.stringify([{ role: "meta", utility: "select" }]);
  const overlay = JSON.stringify(vectors.layers.slice(1));
  const folded = canvas2dLayerRecords(canvas2dFoldedLayersJson(base, overlay));
  expect([...nav.canvasSelectedIdsV1(folded)]).toEqual(vectors.selected);
  expect(nav.canvasContentBoundsV1(folded, new Set(["wall"]))).toEqual(vectors.wallBounds);
});

test("0752 escrow preserves print pens and composite selection geometry", () => {
  const rows = JSON.parse(readFileSync(join(ticket, "bim-plan-selection-fragment-0752.json"), "utf8"));
  for (const row of rows) bytes(row.after);
  const guest = rows.find((row: { before: string }) => row.before === "8dde3b76b0d1021a6bf87b91f6dd58ec5e7e0badfeaf083b23ebd33df2bef08c");
  const originalGuest = readFileSync(join(generated, "am/01/objects", guest.before), "utf8");
  const changedGuest = bytes(guest.after);
  expect(changedGuest.match(/prefix == "selected:"/g)).toHaveLength(4);
  expect(changedGuest.match(/pen_of\(/g)?.length).toBe(originalGuest.match(/pen_of\(/g)?.length);
  expect(changedGuest).toContain("selection_record(hatch_record(");
  const host = rows.find((row: { path: string }) => row.path === navigation);
  assertSelection(bytes(host.after));
});

test("1607 escrow keeps both composite selection and visible image extents", () => {
  const [host] = JSON.parse(readFileSync(join(ticket, "bim-plan-image-selection-fragment-1607.json"), "utf8"));
  expect(host.path).toBe(navigation);
  const source = bytes(host.after);
  assertSelection(source);
  assertImageBounds(source);
});
