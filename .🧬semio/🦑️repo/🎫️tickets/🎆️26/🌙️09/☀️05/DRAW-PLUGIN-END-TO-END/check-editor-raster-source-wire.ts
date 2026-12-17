import assert from "node:assert/strict";
import { join, resolve } from "node:path";
import sharp from "sharp";

const overlays = new Map<string, string>();
for (const name of process.env.DRAW_VERIFY_LIVE_CANVAS === "1" ? [] : ["editor-raster-source-schema.patch", "editor-raster-source-host.patch", "editor-raster-source-authentication.patch"]) {
  const lines = (await Bun.file(join(import.meta.dir, name)).text()).match(/[^\n]*\n|[^\n]+$/gu) ?? [];
  let path: string | undefined;
  let source: string[] = [];
  let offset = 0;
  let at: number | undefined;
  let before: string[] = [];
  let after: string[] = [];
  const hunk = () => {
    if (at === undefined) return;
    assert.deepEqual(source.slice(at, at + before.length), before, path);
    source.splice(at, before.length, ...after);
    offset += after.length - before.length;
    at = undefined;
    before = [];
    after = [];
  };
  const save = () => {
    hunk();
    if (path) overlays.set(path, source.join(""));
  };
  for (const line of lines) {
    if (line.startsWith("--- a/")) {
      save();
      path = resolve(line.slice(6).trimEnd());
      const text = overlays.get(path) ?? await Bun.file(path).text();
      source = text.replace(/\r\n/gu, "\n").match(/[^\n]*\n|[^\n]+$/gu) ?? [];
      offset = 0;
    } else if (line.startsWith("@@ ")) {
      hunk();
      const start = line.match(/^@@ -(\d+)/u);
      assert(start, line);
      at = Number(start[1]) - 1 + offset;
    } else if (at !== undefined) {
      if (line.startsWith(" ") || line.startsWith("-")) before.push(line.slice(1));
      if (line.startsWith(" ") || line.startsWith("+")) after.push(line.slice(1));
    }
  }
  save();
}
Bun.plugin({
  name: "staged Canvas2d raster sources",
  setup(builder) {
    const paths = [...overlays.keys()].filter((path) => /\.tsx?$/u.test(path));
    const filter = new RegExp("^(?:" + paths.map((path) => RegExp.escape(path)).join("|") + ")$", "u");
    builder.onLoad({filter}, ({path}) => {
      const contents = overlays.get(path);
      assert(contents !== undefined, path);
      return {contents, loader: path.endsWith(".tsx") ? "tsx" : "ts"};
    });
  },
});
const base = resolve("🧰️framework/🔨️modules/🖱️ui/🎬️scene");
const surface = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements");
const { CANVAS2D_SCENE_LANES, canvas2dSceneFromLanes } = await import(join(base,"🛤️lanes/🟦️.ts"));
const { surfaceLaneTexts, surfaceSceneLaneCache } = await import(join(surface,"🗣️Interpreter/🚚️surface-scene-lanes/🟦️.ts"));
const { JsonLayersCanvasSession } = await import(join(surface,"📐️Canvas2dHost/🗂️layers-session/🟦️.ts"));
const fixturePath = join(base,"🧪️tests/🧫️fixtures/🚚️canvas2d-scene-lanes/🔣️.json");
const fixture = JSON.parse(overlays.get(fixturePath) ?? await Bun.file(fixturePath).text());
assert.deepEqual(CANVAS2D_SCENE_LANES, fixture.lanes);
const typedCatalog = resolve("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/🎬️scene/🧾️typed/📇️catalog.json");
const retainedSpec = JSON.parse(overlays.get(typedCatalog) ?? await Bun.file(typedCatalog).text()).records.Canvas2dScene.fields;
assert.deepEqual(retainedSpec.find(([field]: [string]) => field === "rasterSourcesJson"), ["rasterSourcesJson","?text"]);
const { spine, laneTexts, assembled } = fixture.roundTrip;
const rasterKey = "framework.scene.canvas2d.rasterSources";
const layersKey = "framework.scene.canvas2d.layers";
function assemble(texts: Record<string, string>) {
  const record = {id: 1, children: [] as number[]};
  const nodes = new Map();
  for (const [key, value] of Object.entries(texts)) {
    const id = nodes.size + 2;
    record.children.push(id);
    nodes.set(id, {id, key, children: [id + 1], component: {type: "container"}});
    nodes.set(id + 1, {id: id + 1, key: "text", children: [], component: {type: "text", value}});
  }
  const collected = surfaceLaneTexts(record, {nodes}, spine.lanes, CANVAS2D_SCENE_LANES);
  return canvas2dSceneFromLanes(spine, collected);
}
const preview = assemble(laneTexts);
assert.deepEqual(preview, {...assembled, lanes: spine.lanes});
const entries = JSON.parse(preview.rasterSourcesJson) as Array<[string,string]>;
assert.equal(entries.length, 1);
const [asset, uri] = entries[0]!;
const image = await sharp(Buffer.from(uri.split(",")[1]!, "base64")).ensureAlpha().raw().toBuffer();
assert.deepEqual([...image], [231,42,18,255]);
let sourceJson: string | undefined = preview.rasterSourcesJson;
const session = new JsonLayersCanvasSession(() => preview.layersJson, {x: 0, y: 0, zoom: 1}, () => {}, undefined, undefined, undefined, undefined, () => sourceJson);
const parseLayers = Reflect.get(session, "parseLayers").bind(session);
assert.equal(parseLayers()[0].image.src, uri);
sourceJson = undefined;
assert.equal(parseLayers()[0].image.src, undefined);
sourceJson = JSON.stringify([[asset,uri],[asset,"duplicate"]]);
assert.equal(parseLayers()[0].image.src, undefined);
for (const key of [rasterKey, layersKey]) {
  const original = laneTexts[key];
  for (const mismatched of [original.replace("asset:seal", "asset:dead"), original.slice(0,-1)]) {
    surfaceSceneLaneCache.clear();
    const wrong = assemble({...laneTexts, [key]: mismatched});
    assert.equal(key === rasterKey ? wrong.rasterSourcesJson : wrong.layersJson, key === rasterKey ? undefined : "[]");
  }
}
console.log("Staged Canvas2d wire agreement, strict lane rejection, resolved Editor image, and Sharp fixture passed.");
