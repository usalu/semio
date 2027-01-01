import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import { canvas2dSceneFromLanes } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🟦️.ts";

const root = import.meta.dirname;
const objects = join(root, "🗑️generated", "sheet-objects");
const fixtureTail = "/canvas-outline.json";
const geometry = '[{"id":"section-layers"}]';
const layerKey = "framework.scene.canvas2d.layers";
const outlineKey = "framework.scene.canvas2d.selectionOutline";

function verifiedReview(file: string, pin: string) {
  const review = readFileSync(join(root, file));
  expect(Bun.SHA256.hash(review, "hex")).toBe(pin);
  return JSON.parse(review.toString()).changes.map((row: { path: string; after: string }) => {
    const bytes = readFileSync(join(objects, row.after));
    expect(Bun.SHA256.hash(bytes, "hex")).toBe(row.after);
    return { ...row, source: bytes.toString() };
  });
}

test("Section outline pages fold into the same geometry and clear independently", () => {
  const sources = verifiedReview("bim-section-paged-outline-transport-review.json", "7b9e3211a7f0835833431cd62c71c5fbc6318278d829ee87441952efcc30095b");
  const fixture = JSON.parse(sources.find((row: {path: string}) => row.path.endsWith(fixtureTail)).source);
  const spine = { cameraX: 0, cameraY: 0, zoom: 1, layersJson: "[]" };
  const db = new Database(":memory:");
  try {
    const rows = db.query<{ offset: number; id: string }, [string]>("SELECT json_extract(value, '$.offset') AS offset, json_extract(value, '$.rows[0].id') AS id FROM json_each(?)").all(JSON.stringify(fixture.pages));
    for (const [i, page] of fixture.pages.entries()) {
      const outline = JSON.stringify(page);
      const scene = canvas2dSceneFromLanes(spine, new Map([[layerKey, geometry], [outlineKey, outline]]));
      expect(scene.layersJson).toBe(geometry);
      expect(JSON.parse(scene.selectionOutlineJson!)).toEqual(page);
      expect(rows[i]).toEqual({ offset: page.offset, id: page.rows[0].id });
    }
    const cleared = canvas2dSceneFromLanes(spine, new Map([[layerKey, geometry]]));
    expect(cleared.layersJson).toBe(geometry);
    expect(cleared.selectionOutlineJson).toBeUndefined();
  } finally { db.close(); }
});

test("exact Section publication sources parse and preserve existing drawing resources", async () => {
  const transport = verifiedReview("bim-section-paged-outline-transport-review.json", "7b9e3211a7f0835833431cd62c71c5fbc6318278d829ee87441952efcc30095b");
  const publication = verifiedReview("bim-section-outline-publication-review.json", "e1a53dfb1e76d2d64fd02bbe8c78079747d0e18b4561b621de5c0fc41957925d");
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  for (const row of [...transport, ...publication].filter(row => row.path.endsWith(".rs"))) {
    expect(parser.parse(row.source).rootNode.hasError()).toBe(false);
  }
  const retained = transport.find((row: {path: string}) => row.path.endsWith("🪟️window/🦀️.rs")).source;
  expect(retained).toContain("scene_lane_hash(payload)");
  expect(retained).toContain("scene_resource_limit(lanes)?.checked_sub(supplied_nodes)");
  expect(retained).toContain("remaining -= cost");
  expect(retained).toContain("scene-resource.duplicate-outline");
  expect(publication[0].source).toContain("canvas2d_surface_from_pages_with_outline");
  expect(publication[1].source).toContain("scene.selection_outline_json = outline");
});
