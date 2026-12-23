import assert from "node:assert/strict";
import Ajv from "ajv";
import { geoMercator } from "d3-geo";
import { PNG } from "pngjs";
import protobuf from "protobufjs";
import { createServer } from "node:http";
import { mkdtempSync, mkdirSync, existsSync, writeFileSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { once } from "node:events";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import corpus from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { GIS_MAP_DEFAULT_PREFETCH_BOUNDS, listMapTilesForBounds, isCompleteMapTile, isPublicOsmTileTemplate, lonLatToTileXY, mapTileCacheRoots, mapTileFailureManifestPath, prefetchMapTiles, GIS_MAP_OSM_PREFETCH_REFUSAL, GIS_MAP_TILE_PROVIDERS, type GisMapTileProvidersV1 } from "../🟦️.ts";

function oracleDecodes(kind: string, bytes: Buffer): boolean {
  try {
    if (kind === "osm") return PNG.sync.read(bytes).width > 0;
    const reader = protobuf.Reader.create(bytes);
    while (reader.pos < reader.len) reader.skipType(reader.uint32() & 7);
    return reader.pos === reader.len && bytes.length > 0;
  } catch {
    return false;
  }
}

/** 🧪️ Checks schema-owned coordinates and real bounded HTTP cache work against independent oracles. */
export async function proveGisMapTilesV1(artifactRoot: string): Promise<number> {
  const validate = new Ajv({ strict: true, allErrors: true }).compile(schema);
  const projection = geoMercator().scale(1 / (2 * Math.PI)).translate([0.5, 0.5]);
  for (const row of corpus.coordinates) {
    const actual = lonLatToTileXY(row.longitude, row.latitude, row.zoom);
    const point = projection([row.longitude, row.latitude])!;
    const n = 2 ** row.zoom;
    const oracle = { x: Math.max(0, Math.min(n - 1, Math.floor(point[0] * n))), y: Math.max(0, Math.min(n - 1, Math.floor(point[1] * n))) };
    assert.deepEqual(oracle, row.expected);
    assert.deepEqual(actual, JSON.parse(JSON.stringify(oracle)));
  }
  for (const row of corpus.plans) {
    assert(validate(row.input), JSON.stringify(validate.errors));
    const tiles = listMapTilesForBounds(row.input.bounds, row.input.zMin, row.input.zMax);
    assert.equal(tiles.length, row.count);
    assert.deepEqual(tiles[0], row.first);
    assert.deepEqual(tiles.at(-1), row.last);
  }
  assert(listMapTilesForBounds(GIS_MAP_DEFAULT_PREFETCH_BOUNDS, 8, 8).length > listMapTilesForBounds(GIS_MAP_DEFAULT_PREFETCH_BOUNDS, 2, 2).length);
  for (const row of corpus.hostile) assert.throws(() => listMapTilesForBounds(row.bounds, row.zMin, row.zMax));
  for (const row of corpus.tiles) {
    const bytes = Buffer.from(row.hex, "hex");
    assert.equal(oracleDecodes(row.kind, bytes), row.valid, row.name);
    assert.equal(isCompleteMapTile(row.kind as "osm" | "vt", bytes), row.valid, row.name);
  }
  for (const row of corpus.providers) assert.equal(isPublicOsmTileTemplate(row.template), row.refused, row.template);
  const png = Buffer.from(corpus.tiles.find(row => row.kind === "osm" && row.valid)!.hex, "hex");
  const mvt = Buffer.from(corpus.tiles.find(row => row.kind === "vt" && row.valid)!.hex, "hex");
  const validateFailures = new Ajv({ strict: true }).compile(schema.definitions.TileFailures);
  mkdirSync(artifactRoot, { recursive: true });
  const sandbox = mkdtempSync(join(artifactRoot, "gis-tiles-"));
  let requests = 0;
  let delay = false;
  let oversized = false;
  let base = "";
  let statuses: number[] = [];
  const abort = new AbortController();
  const server = createServer((request, response) => {
    requests++;
    assert.equal(request.headers["user-agent"], "OwnedTileOracle/1");
    if (delay) { abort.abort(); return; }
    if (oversized) { response.setHeader("content-length", 3 * 1024 * 1024); response.end(); return; }
    if (request.url === "/vector.json") { response.setHeader("content-type", "application/json"); response.end(JSON.stringify({ tiles: [base + "/vector/{z}/{x}/{y}.pbf"] })); }
    else {
      const status = statuses.shift() ?? 200;
      response.statusCode = status;
      if (status !== 200) response.setHeader("retry-after", "0");
      response.end(status !== 200 ? "" : request.url?.endsWith(".pbf") ? mvt : png);
    }
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const address = server.address();
  assert(address && typeof address === "object");
  base = "http://127.0.0.1:" + address.port;
  const providers: GisMapTileProvidersV1 = { rasterTemplate: base + "/raster/{z}/{x}/{y}.png", vectorTileJson: base + "/vector.json", userAgent: "OwnedTileOracle/1" };
  try {
    const progress: [number, number][] = [];
    const initial = await prefetchMapTiles({ repoRoot: sandbox, zMaxRaster: 0, zMaxVector: 0, delayMs: 0, providers, progress: (completed, total) => progress.push([completed, total]), log: () => {} });
    assert.deepEqual(initial, { downloaded: 2, skipped: 0, failed: 0, refused: 0, cancelled: false });
    assert.equal(requests, 3);
    assert.deepEqual(progress.at(-1), [2, 2]);
    const roots = mapTileCacheRoots(sandbox);
    assert.deepEqual(readFileSync(resolve(roots.osm, "0/0/0.png")), png);
    const skipped = await prefetchMapTiles({ repoRoot: sandbox, zMaxRaster: 0, zMaxVector: 0, delayMs: 0, providers, log: () => {} });
    assert.deepEqual(skipped, { downloaded: 0, skipped: 2, failed: 0, refused: 0, cancelled: false });
    assert.equal(requests, 3);
    oversized = true;
    const refused = await prefetchMapTiles({ repoRoot: sandbox, vector: false, zMaxRaster: 0, skipExisting: false, providers, log: () => {} });
    assert.deepEqual(refused, { downloaded: 0, skipped: 0, failed: 1, refused: 0, cancelled: false });
    assert.deepEqual(readFileSync(resolve(roots.osm, "0/0/0.png")), png);
    oversized = false;
    const raster = { repoRoot: sandbox, vector: false, zMaxRaster: 0, delayMs: 0, retryDelayMs: 0, providers, log: () => {} };
    const file = resolve(roots.osm, "0/0/0.png");
    writeFileSync(file, png.subarray(0, 40));
    let before = requests;
    assert.equal((await prefetchMapTiles(raster)).downloaded, 1);
    assert.equal(requests - before, 1);
    assert.deepEqual(readFileSync(file), png);
    assert(!existsSync(mapTileFailureManifestPath(sandbox)));
    for (const row of corpus.responses) {
      rmSync(file, { force: true });
      statuses = [...row.statuses];
      before = requests;
      const result = await prefetchMapTiles(raster);
      assert.equal(requests - before, row.requests, row.name);
      assert.equal(result.downloaded, row.downloaded, row.name);
      assert.equal(result.failed, 1 - row.downloaded, row.name);
      assert.equal(existsSync(file), row.downloaded === 1, row.name);
      assert.equal(existsSync(mapTileFailureManifestPath(sandbox)), row.downloaded === 0, row.name);
      if (row.reason) {
        const failures = JSON.parse(readFileSync(mapTileFailureManifestPath(sandbox), "utf8"));
        assert(validateFailures(failures));
        assert.deepEqual(failures, [{ kind: "osm", z: 0, x: 0, y: 0, reason: row.reason }], row.name);
      }
    }
    assert.equal((await prefetchMapTiles(raster)).downloaded, 1);
    assert(!existsSync(mapTileFailureManifestPath(sandbox)));
    assert.deepEqual(readdirSync(resolve(roots.osm, "0/0")), ["0.png"]);
    const realFetch = globalThis.fetch;
    const lines: string[] = [];
    let publicRequests = 0;
    globalThis.fetch = (async () => { publicRequests++; throw Error("network forbidden"); }) as unknown as typeof fetch;
    try {
      const policy = { repoRoot: join(sandbox, "policy"), vector: false, zMaxRaster: 0, providers: GIS_MAP_TILE_PROVIDERS, log: (line: string) => lines.push(line) };
      assert.deepEqual(await prefetchMapTiles(policy), { downloaded: 0, skipped: 0, failed: 0, refused: 1, cancelled: false });
      assert.deepEqual(await prefetchMapTiles({ ...policy, skipExisting: false }), { downloaded: 0, skipped: 0, failed: 0, refused: 1, cancelled: false });
    } finally { globalThis.fetch = realFetch; }
    assert.equal(publicRequests, 0);
    assert(lines.includes(GIS_MAP_OSM_PREFETCH_REFUSAL.en) && lines.includes(GIS_MAP_OSM_PREFETCH_REFUSAL.de));
    delay = true;
    const cancelled = await prefetchMapTiles({ repoRoot: join(sandbox, "cancelled"), vector: false, zMaxRaster: 0, delayMs: 0, providers, signal: abort.signal, log: () => {} });
    assert.equal(cancelled.cancelled, true);
    assert.equal(cancelled.downloaded, 0);
    assert(!existsSync(resolve(mapTileCacheRoots(join(sandbox, "cancelled")).osm, "0/0/0.png")));
    return corpus.coordinates.length + corpus.plans.length + corpus.hostile.length + corpus.tiles.length + corpus.providers.length + corpus.responses.length + 6;
  } finally {
    await new Promise<void>((resolveClose, reject) => { server.close(error => error ? reject(error) : resolveClose()); server.closeAllConnections(); });
    rmSync(sandbox, { recursive: true, force: true });
  }
}
