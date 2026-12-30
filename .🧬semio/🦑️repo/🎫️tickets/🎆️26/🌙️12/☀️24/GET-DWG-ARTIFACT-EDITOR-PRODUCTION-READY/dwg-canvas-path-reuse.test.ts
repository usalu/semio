import {afterEach, expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import fixture from "./dwg-canvas-path-reuse.json" with {type:"json"};

const host = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost");
const paint = resolve(host, "🎨️paint/🟦️.ts");
const session = resolve(host, "🗂️layers-session/🟦️.ts");
const {preparedCanvasSource} = await import("./dwg-canvas-path-reuse.mjs");
if (process.env.SEMIO_DWG_CANVAS_PATH_CANDIDATE === "1") {
  Bun.plugin({name:"held canvas path candidate",setup(builder) {
    builder.onLoad({filter:/📐️Canvas2dHost[\\/]🎨️paint[\\/]🟦️\.ts$/u}, input => ({
      contents:preparedCanvasSource("paint",readFileSync(input.path,"utf8")),loader:"ts",
    }));
  }});
}
const module = await import(paint);
type Geometry = Parameters<typeof module.buildScenePath>[0];
type Counters = Record<string,number>;
const runtime = globalThis as typeof globalThis & {__semioCounters?:Counters};

class CapturedPath {
  constructor(readonly svg: string) {}
}
const realPath = globalThis.Path2D;

afterEach(() => {
  globalThis.Path2D = realPath;
  delete runtime.__semioCounters;
});

/** 🧮️ Computes the expected simple SVG path with SQLite. */
function sqlitePath(geometry: unknown): string | null {
  const oracle = new Database(":memory:",{strict:true});
  try {
    return oracle.query(`SELECT group_concat(command, ' ') AS svg FROM (
      SELECT CASE json_extract(value, '$.kind')
        WHEN 'move' THEN printf('M %d %d', json_extract(value, '$.to[0]'), json_extract(value, '$.to[1]'))
        WHEN 'line' THEN printf('L %d %d', json_extract(value, '$.to[0]'), json_extract(value, '$.to[1]'))
        WHEN 'close' THEN 'Z' END AS command
      FROM json_each(?) ORDER BY CAST(key AS INTEGER)
    )`).get(JSON.stringify(geometry ?? []))!.svg as string | null;
  } finally {oracle.close();}
}

test("the public direct painter reflects changes to a caller's reused segment array", () => {
  globalThis.Path2D = CapturedPath as typeof Path2D;
  runtime.__semioCounters = {};
  const mutable = structuredClone(fixture.moved);
  const draw = () => module.buildScenePath(mutable as Geometry) as unknown as CapturedPath;
  const before = draw();
  expect(before.svg).toBe(sqlitePath(mutable)!);
  mutable[1]!.to[0] = 11;
  expect(draw().svg).toBe(sqlitePath(mutable)!);
  expect(draw().svg).not.toBe(before.svg);
  expect(runtime.__semioCounters["canvas.path"]).toBe(3);
});

for (const sample of fixture.cases) test(sample.name, () => {
  globalThis.Path2D = CapturedPath as typeof Path2D;
  runtime.__semioCounters = {};
  const read = module.createScenePathReader();
  const segments = {first:fixture.geometry,copy:structuredClone(fixture.geometry),moved:fixture.moved,empty:[],missing:undefined};
  const seen = new Map<string,Path2D|null>();
  for (const step of sample.steps as (keyof typeof segments)[]) {
    const current = read(segments[step] as Geometry);
    expect((current as unknown as CapturedPath|null)?.svg ?? null).toBe(sqlitePath(segments[step]));
    if (seen.has(step)) expect(current).toBe(seen.get(step));
    seen.set(step,current);
  }
  expect(runtime.__semioCounters["canvas.path"] ?? 0).toBe(sample.builds);
});

test("paths are scoped to one decoded canvas scene", () => {
  globalThis.Path2D = CapturedPath as typeof Path2D;
  const geometry = fixture.geometry as Geometry;
  expect(module.createScenePathReader()(geometry)).not.toBe(module.createScenePathReader()(geometry));
  const held = preparedCanvasSource("session",readFileSync(session,"utf8"));
  expect(held).toContain("this.parsedLayers = { json, layers, readPath: createScenePathReader() }");
  expect(held).toContain("this.parsedLayers = null");
  expect(held).toContain("rasterSources, inks, readPath)");
  expect(held).toContain("rasterSources, inks, undefined, readPath)");
});

test("repaints retain both a clip and a path while preserving the drawn SVG", () => {
  globalThis.Path2D = CapturedPath as typeof Path2D;
  runtime.__semioCounters = {};
  const history: [string, string][] = [];
  const ctx = {
    save() {}, restore() {}, transform() {}, setTransform() {},
    clip(path: CapturedPath) { history.push(["clip",path.svg]); },
    fill(path: CapturedPath) { history.push(["fill",path.svg]); },
  } as unknown as CanvasRenderingContext2D;
  const layer = {
    viewportAnchored:true,
    clipPaths:[{segments:fixture.moved as Geometry}],
    segments:fixture.geometry as Geometry,
    fill:{kind:"solid",color:[0,0,0,1]},
  } as Parameters<typeof module.drawSceneNode>[1];
  const images = new Map<string,HTMLImageElement>();
  const read = module.createScenePathReader();
  for (let frame=0; frame<2; frame++) module.drawSceneNode(ctx,layer,images,1,undefined,undefined,undefined,read);
  const clip = sqlitePath(fixture.moved);
  const fill = sqlitePath(fixture.geometry);
  expect(history).toEqual([["clip",clip],["fill",fill],["clip",clip],["fill",fill]]);
  expect(runtime.__semioCounters["canvas.path"]).toBe(2);
});

test("shared scene record mutation changes the next retained path",async()=>{
  globalThis.Path2D = CapturedPath as typeof Path2D;
  const {canvas2dLayerRecords}=await import(resolve("🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🧩️records/🟦️.ts"));
  const json=JSON.stringify([{id:fixture.sharedAlias.recordId,segments:fixture.geometry}]),first=canvas2dLayerRecords(json),second=canvas2dLayerRecords(json);
  expect(first[0]).toBe(second[0]);
  const geometry=(first[0] as unknown as {segments:typeof fixture.geometry}).segments,alias=(second[0] as unknown as {segments:typeof fixture.geometry}).segments,point=alias[fixture.sharedAlias.segment]!.to!,previous=point[fixture.sharedAlias.coordinate]!;
  const read=module.createScenePathReader();read(geometry as Geometry);
  try {point[fixture.sharedAlias.coordinate]=fixture.sharedAlias.value;expect(sqlitePath(geometry)).toBe(fixture.sharedAlias.expected);expect((read(geometry as Geometry) as unknown as CapturedPath).svg).toBe(fixture.sharedAlias.expected);}
  finally {point[fixture.sharedAlias.coordinate]=previous;}
});
