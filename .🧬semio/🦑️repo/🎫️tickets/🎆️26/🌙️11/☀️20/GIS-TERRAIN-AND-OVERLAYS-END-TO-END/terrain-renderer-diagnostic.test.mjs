import assert from "node:assert/strict";
import { test } from "node:test";
import { instrumentTerrainRenderer, isTerrainRendererRequest } from "./terrain-renderer-diagnostic.mjs";

const source = [
  'this.style = style;',
  'session.set_elevation_grid_json(this.style.elevationGridJson)',
  'const rows = parseVisibleTerrainTilesJson(session.visible_terrain_tiles_json(this.cameraJson));',
  'const mesh = JSON.parse(session.terrain_tile_mesh_json(z, x, y));',
  'if (!style) return null;',
].join('\n');

test("matches only the exact same-origin Terrain layer module", () => {
  const base = "http://127.0.0.1:1234";
  assert(isTerrainRendererRequest(base, base + "/@fs/work/🗺️WorldTerrainLayer/🟦️.tsx?t=1"));
  assert(!isTerrainRendererRequest(base, "http://127.0.0.1:1235/@fs/work/🗺️WorldTerrainLayer/🟦️.tsx"));
  assert(!isTerrainRendererRequest(base, base + "/@fs/work/🗺️WorldTerrainLayer/other.tsx"));
});

test("instruments all anchors or leaves unmatched source untouched", () => {
  const result = instrumentTerrainRenderer(source);
  assert.equal(result.matched, true);
  assert.doesNotThrow(() => new Function("function render() {" + result.source + "}"));
  assert.equal(result.source.split("session.set_elevation_grid_json(this.style.elevationGridJson)").length - 1, 1);
  for (const key of ["grid-shape", "grid-admission", "visible-tiles", "mesh", "committed-layer"]) assert(result.source.includes(key));
  const missing = source.replace('if (!style) return null;', '');
  assert.deepEqual(instrumentTerrainRenderer(missing), { matched: false, source: missing });
  assert.deepEqual(instrumentTerrainRenderer(source + source), { matched: false, source: source + source });
});
