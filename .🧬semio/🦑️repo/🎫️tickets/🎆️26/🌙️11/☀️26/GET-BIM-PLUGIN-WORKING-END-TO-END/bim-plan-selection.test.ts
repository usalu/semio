import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { applyPatch, parsePatch } from "diff";
import { canvas2dFoldedLayersJson, canvas2dLayerRecords } from "@semio-tech/framework";
import vectors from "./bim-plan-selection.vectors.json";

const navigation = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧭️navigation/🟦️.ts";
const patch = readFileSync(new URL("./bim-plan-selection-proposal.patch", import.meta.url), "utf8");
const proposal = parsePatch(patch).find(row => row.oldFileName === "a/" + navigation);
if (!proposal) throw Error("No navigation proposal");
const original = readFileSync(navigation, "utf8");
const updated = applyPatch(original, proposal);
if (updated === false) throw Error("Navigation patch no longer applies");
const load = (source: string) => {
  const tree = ts.createSourceFile(navigation, source, ts.ScriptTarget.Latest, true);
  const names = ["canvasSelectedIdsV1", "layerPoints", "canvasContentBoundsV1"];
  const code = names.map(name => {
    const node = tree.statements.find(row => ts.isFunctionDeclaration(row) && row.name?.text === name);
    if (!node) throw Error("Missing " + name);
    return node.getText(tree).replace(/^export /, "");
  }).join("\n");
  return new Function(new Bun.Transpiler({ loader: "ts" }).transformSync(code) + ";return {canvasSelectedIdsV1, canvasContentBoundsV1}")();
};

test("live host loses composite target bounds before the proposal", () => {
  const live = load(original);
  expect(live.canvasContentBoundsV1(vectors.layers, new Set(["wall"]))).toBeNull();
  expect([...live.canvasSelectedIdsV1(vectors.layers)]).toContain("selected:face");
});

test("proposal maps multiple selected records to elements and fits their transformed paths", () => {
  const next = load(updated);
  expect([...next.canvasSelectedIdsV1(vectors.layers)]).toEqual(vectors.selected);
  expect(next.canvasContentBoundsV1(vectors.layers, new Set(["wall"]))).toEqual(vectors.wallBounds);
  expect(next.canvasContentBoundsV1(vectors.layers, new Set(vectors.selected))).toEqual(vectors.allSelectedBounds);
  expect(next.canvasContentBoundsV1(vectors.layers, new Set(["missing"]))).toBeNull();
});

test("retained overlay folding keeps composite selection available to the host", () => {
  const next = load(updated);
  const base = JSON.stringify([{ role: "meta", utility: "select" }]);
  const overlay = JSON.stringify(vectors.layers.slice(1));
  const folded = canvas2dLayerRecords(canvas2dFoldedLayersJson(base, overlay));
  expect([...next.canvasSelectedIdsV1(folded)]).toEqual(vectors.selected);
  expect(next.canvasContentBoundsV1(folded, new Set(["wall"]))).toEqual(vectors.wallBounds);
});

test("native producer marks only selected highlights with their element target", () => {
  expect(patch).toContain('("selected".to_string(), DslValue::Bool(true))');
  expect(patch).toContain('("pickId".to_string(), DslValue::String(element.to_string()))');
  expect(patch.match(/prefix == "selected:"/g)).toHaveLength(3);
});

test("0752 escrow preserves print pens and the exact reviewed host transform", () => {
  const ticket = dirname(fileURLToPath(import.meta.url));
  const generated = join(ticket, String.fromCodePoint(0x1f5d1, 0xfe0f) + "generated");
  const rows = JSON.parse(readFileSync(join(ticket, "bim-plan-selection-fragment-0752.json"), "utf8"));
  const digest = (data: string | Buffer) => createHash("sha256").update(data).digest("hex");
  const bytes = (hash: string) => readFileSync(join(generated, "sheet-objects", hash), "utf8");
  for (const row of rows) expect(digest(bytes(row.after))).toBe(row.after);
  const guest = rows.find((row: { before: string }) => row.before === "8dde3b76b0d1021a6bf87b91f6dd58ec5e7e0badfeaf083b23ebd33df2bef08c");
  const originalGuest = readFileSync(join(generated, "am/01/objects", guest.before), "utf8");
  const changedGuest = bytes(guest.after);
  expect(changedGuest.match(/prefix == "selected:"/g)).toHaveLength(4);
  expect(changedGuest.match(/pen_of\(/g)?.length).toBe(originalGuest.match(/pen_of\(/g)?.length);
  expect(changedGuest).toContain("selection_record(hatch_record(");
  const host = rows.find((row: { path: string }) => row.path === navigation);
  expect(bytes(host.after)).toBe(updated);
});
