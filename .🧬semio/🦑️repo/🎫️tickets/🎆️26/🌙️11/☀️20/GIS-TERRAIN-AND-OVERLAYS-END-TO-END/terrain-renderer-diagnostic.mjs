export function isTerrainRendererRequest(origin, address) {
  try { const url = new URL(address); return url.origin === origin && decodeURIComponent(url.pathname).endsWith("/🗺️WorldTerrainLayer/🟦️.tsx"); } catch { return false; }
}

export function instrumentTerrainRenderer(source) {
  const changes = [
    ['this.style = style;', `this.style = style;
      try { const g = style.elevationGridJson ? JSON.parse(style.elevationGridJson) : null; const rows = g?.rowsMillimetres; const bounds = g?.bounds; __terrainDiagnostic("grid-shape", { present: !!g, rows: Array.isArray(rows) ? rows.length : null, columns: Array.isArray(rows?.[0]) ? rows[0].length : null, rectangular: Array.isArray(rows) && rows.length <= 65 && rows.every(r => Array.isArray(r) && r.length <= 65 && r.length === rows[0]?.length), boundsValid: Array.isArray(bounds) && bounds.length === 4 && bounds.every(Number.isFinite) && bounds[0] >= -180 && bounds[2] <= 180 && bounds[0] < bounds[2] && bounds[1] >= -90 && bounds[3] <= 90 && bounds[1] < bounds[3], hasMask: typeof g?.missingSamples === "string" }); } catch { __terrainDiagnostic("grid-shape", { parseFailed: true }); }`],
    ['session.set_elevation_grid_json(this.style.elevationGridJson)', '((accepted) => { __terrainDiagnostic("grid-admission", { accepted }); return accepted; })(session.set_elevation_grid_json(this.style.elevationGridJson))'],
    ['const rows = parseVisibleTerrainTilesJson(session.visible_terrain_tiles_json(this.cameraJson));', 'const rows = parseVisibleTerrainTilesJson(session.visible_terrain_tiles_json(this.cameraJson)); __terrainDiagnostic("visible-tiles", { count: rows.length });'],
    ['const mesh = JSON.parse(session.terrain_tile_mesh_json(z, x, y));', 'const mesh = JSON.parse(session.terrain_tile_mesh_json(z, x, y)); __terrainDiagnostic("mesh", { present: !!mesh, vertices: mesh?.positions?.length / 3 || 0, indices: mesh?.indices?.length || 0 });'],
    ['if (!style) return null;', 'useEffect(() => { __terrainDiagnostic("committed-layer", { style: !!style, geometries: geometries.size }); }, [style, geometries]); if (!style) return null;'],
  ];
  if (changes.some(([before]) => source.split(before).length !== 2)) return { matched: false, source };
  const prelude = 'let __terrainDiagnosticCount = 0; const __terrainDiagnostic = (event, data) => { if (__terrainDiagnosticCount++ < 30) console.info("[TERRAIN-DIAGNOSTIC] " + JSON.stringify({ event, ...data })); };\n';
  return { matched: true, source: prelude + changes.reduce((body, [before, after]) => body.replace(before, after), source) };
}
