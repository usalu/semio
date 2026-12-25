import { afterEach, expect, test } from "vitest";
import Ajv from "ajv";
import schema from "../../🚦️load-status/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import type { TerrainLoadStatus } from "../../🚦️load-status/🟦️.ts";
import { TerrainTileRenderer, type TerrainTileSource } from "../🟦️.ts";
import type { TerrainWasmSession } from "../../../🪪️WasmSessionLoader/🟦️.tsx";

const validate = new Ajv().compile(schema);
const originalFetch = globalThis.fetch;
const disposals: (() => void)[] = [];
afterEach(() => {
  for (const dispose of disposals.splice(0)) dispose();
  globalThis.fetch = originalFetch;
});

type Behaviour = number | string;
const settle = () => new Promise((resolve) => setTimeout(resolve, 20));
const keys = (responses: Record<string, Behaviour>) => Object.keys(responses);

function fakeSession(responses: Record<string, Behaviour>, mode: string, freed: { count: number }): TerrainWasmSession {
  const names = keys(responses);
  return {
    free: () => void ++freed.count,
    set_project_origin: () => undefined,
    set_exaggeration: () => undefined,
    set_sun: () => undefined,
    set_elevation_grid_json: () => mode !== "rejects-grid",
    pickElevationGridJson: () => "panic",
    visible_terrain_tiles_json: () => mode === "bad-visible" ? "panic" : JSON.stringify(names.map((key, x) => ({ z: 1, x, y: 0, key }))),
    upload_elevation_tile: (_z, x) => responses[names[x]!] !== "undecodable",
    evict_terrain_tile: () => undefined,
    terrain_tile_mesh_json: (_z, x) => responses[names[x]!] === "no-mesh" ? "null" : "{}",
    terrain_overlay_tile_json: () => "panic",
    terrain_origin_elevation: () => 0,
  };
}

function start(source: Partial<TerrainTileSource>, responses: Record<string, Behaviour>, session: () => string) {
  const statuses: TerrainLoadStatus[] = [];
  const freed = { count: 0 };
  let meshes = 0;
  globalThis.fetch = (async (input: unknown, init?: RequestInit) => {
    const x = Number(String(input).match(/\/1\/(\d+)\/0/)![1]);
    const behaviour = responses[keys(responses)[x]!]!;
    if (behaviour === "offline") throw new TypeError("offline");
    if (behaviour === "never") return new Promise((_resolve, reject) => init!.signal!.addEventListener("abort", () => reject(init!.signal!.reason)));
    return new Response(new Uint8Array(1), { status: typeof behaviour === "number" ? behaviour : 200 });
  }) as typeof fetch;
  const renderer = new TerrainTileRenderer(
    { tileUrlTemplate: "https://dem.test/{z}/{x}/{y}.png", projectOriginLon: 0, projectOriginLat: 0, exaggeration: 1, ...source },
    () => undefined,
    {
      createSession: async () => {
        if (session() === "throws") throw new Error("wasm");
        return fakeSession(responses, session(), freed);
      },
      geometry: () => (++meshes, { dispose: () => undefined }),
      publish: (status) => void statuses.push(status),
    },
  );
  disposals.push(() => renderer.dispose());
  return { renderer, statuses, freed, last: () => statuses.at(-1), meshes: () => meshes };
}

test("tile answers are counted into the status", async () => {
  for (const row of fixture.tiles) {
    const run = start({}, row.responses, () => "ok");
    run.renderer.scheduleRefresh("camera");
    await run.renderer.init();
    await settle();
    expect(run.last(), row.id).toEqual(row.status as TerrainLoadStatus);
    for (const status of run.statuses) expect(validate(status), row.id).toBe(true);
  }
});

test("a terrain that cannot start says why", async () => {
  for (const row of fixture.setups) {
    const run = start({ ...("template" in row ? { tileUrlTemplate: row.template } : {}), ...("grid" in row ? { elevationGridJson: row.grid } : {}) }, { a: 200 }, () => ("session" in row ? row.session! : "ok"));
    run.renderer.scheduleRefresh("camera");
    await run.renderer.init();
    await settle();
    expect(run.last(), row.id).toEqual({ kind: "failed", failure: row.failure } as TerrainLoadStatus);
  }
});

test("retry starts a failed engine again", async () => {
  let mode = "throws";
  const run = start({}, { a: 200 }, () => mode);
  run.renderer.scheduleRefresh("camera");
  await run.renderer.init();
  mode = "ok";
  run.renderer.retry();
  await settle();
  expect(run.last()).toEqual({ kind: "tiles", total: 1, loaded: 1, failed: 0, retrying: 0, stopped: false, pick: false });
});

test("retry requests a missing tile again and cancel stops pending requests", async () => {
  const responses: Record<string, Behaviour> = { a: 404, b: "never" };
  const run = start({}, responses, () => "ok");
  run.renderer.scheduleRefresh("camera");
  await run.renderer.init();
  await settle();
  run.renderer.cancel();
  await settle();
  expect(run.last()).toEqual({ kind: "tiles", total: 2, loaded: 0, failed: 1, retrying: 0, stopped: true, pick: false });
  responses.a = 200;
  responses.b = 200;
  run.renderer.retry();
  await settle();
  expect(run.last()).toEqual({ kind: "tiles", total: 2, loaded: 2, failed: 0, retrying: 0, stopped: false, pick: false });
});

test("unreadable pick and overlay answers are reported, not thrown", async () => {
  const run = start({ elevationGridJson: "{}" }, { a: 200 }, () => "ok");
  run.renderer.scheduleRefresh("camera");
  await run.renderer.init();
  expect(run.renderer.pickElevationGrid([0, 0, 1], [0, 0, -1])).toBeNull();
  expect(run.last()).toMatchObject({ kind: "tiles", pick: true });
  expect(run.renderer.getTerrainOverlayTile("a", "{}")).toBeNull();
});

test("an edited grid replaces the mounted mesh in the running session without a blank frame", async () => {
  let sessions = 0;
  const disposed: number[] = [];
  const emitted: number[][] = [];
  let meshes = 0;
  const source = { tileUrlTemplate: "", elevationGridJson: "1", projectOriginLon: 0, projectOriginLat: 0, exaggeration: 1 };
  const renderer = new TerrainTileRenderer<{ id: number; dispose(): void }>(source, (map) => void emitted.push([...map.values()].map((geometry) => geometry.id)), {
    createSession: async () => (sessions++, fakeSession({ a: 200 }, "ok", { count: 0 })),
    geometry: () => {
      const id = ++meshes;
      return { id, dispose: () => void disposed.push(id) };
    },
    publish: () => undefined,
    shade: (_geometry, exaggeration) => exaggeration > 0,
  });
  disposals.push(() => renderer.dispose());
  renderer.scheduleRefresh("camera");
  await renderer.init();
  renderer.update({ ...source });
  renderer.update({ ...source, elevationGridJson: "2" });
  renderer.update({ ...source, elevationGridJson: "2", exaggeration: 3 });
  renderer.relight({ azimuthDegrees: 90, altitudeDegrees: 45 });
  expect({ sessions, emitted, disposed }).toEqual({ sessions: 1, emitted: [[1], [2], [3], [3]], disposed: [1, 2] });
  renderer.update({ ...source, elevationGridJson: "2", exaggeration: 0 });
  renderer.relight({ azimuthDegrees: 91, altitudeDegrees: 45 });
  expect(emitted.at(-1)).toEqual([5]);
});
