import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import fixture from "./engine-demo.json" with { type: "json" };
import scale from "./engine-scale.json" with { type: "json" };
import reference from "./engine-pack-reference.json" with { type: "json" };
import { captureEnginePinsV1, installEnginePinsV1, requireEnginePinHitsV1 } from "./engine-pack-pins";

const origin = new URL(process.argv.find(arg => arg.startsWith("http://")) ?? "http://127.0.0.1:58421/proof/engines/");
const profile = process.argv.includes("--profile");
assert.equal(origin.hostname, "127.0.0.1");
const entry = resolve(import.meta.dir, "engine-pack-entry.ts");
let authorHash = "", codecHash = "";
const built = await Bun.build({ entrypoints: [entry], target: "browser", format: "esm", plugins: [{
  name: "isolate-authored-scene-pack",
  setup(build) {
    build.onLoad({ filter: /🖼️dag-overlays\/🟦️\.tsx$/u }, async ({ path }) => {
      const source = await Bun.file(path).text();
      authorHash = createHash("sha256").update(source).digest("hex");
      const binding = source.match(/^import \{ encodePackValue \} from "@semio-tech\/framework\/packs";$/mu)?.[0];
      const helper = source.match(/^export function sceneToSyncPack\(scene: NodeGraphScene\): Uint8Array \{\n  return (?:new Uint8Array\(encodePackValue\(scene\)\)|encodePackValue\(scene\));\n\}/mu)?.[0];
      if (!binding || !helper) throw new Error("Authored helper changed; update the isolation rule after review");
      return { contents: `${binding}\n${helper}\n`, loader: "ts" };
    });
    build.onLoad({ filter: /🎁️packs\/🟦️\.ts$/u }, async ({ path }) => {
      if (!path.includes("/🔨️modules/🎁️packs/")) return;
      const source = await Bun.file(path).text();
      codecHash = createHash("sha256").update(source).digest("hex");
      const start = source.indexOf("//#region 🔖️PackValueCodec");
      const encode = source.indexOf("export function encodePackValue(", start);
      const end = source.indexOf("\n}\n", encode) + 3;
      if (start < 0 || encode < 0 || end < 3) throw new Error("Authored codec layout changed");
      return { contents: `import { readF64, readVarintU64, writeF64, writeVarintU64 } from "../📡️replication/🚪️io/💾️binary/🟦️.ts";\n${source.slice(start, end)}`, loader: "ts" };
    });
  },
}] });
if (!built.success) throw new AggregateError(built.logs, "Could not bundle authored pack helper");
assert.ok(authorHash && codecHash);
const helper = await built.outputs[0]!.text();
if (process.argv.includes("--check-only")) {
  const { sceneToSyncPack, encodePackValue } = await import(`data:text/javascript;base64,${Buffer.from(helper).toString("base64")}`);
  const db = new Database(":memory:");
  try {
    const cases = [fixture.scene, { nodes: [], edges: [], viewport: { x: -0, y: 1.5, zoom: 2 } },
      { nodes: [{ id: "雪𝄞", label: "a\u0000b", bytes: new Uint8Array([0, 1, 128, 255]), nested: { value: null } }], edges: [], viewport: fixture.scene.viewport }];
    const digests: string[] = [];
    for (const scene of cases) {
      const expected = encodePackValue(scene), actual = sceneToSyncPack(scene), other = sceneToSyncPack(scene);
      assert.deepEqual(actual, expected);
      digests.push(createHash("sha256").update(actual).digest("hex"));
      assert.equal(db.query("SELECT hex(?1)=hex(?2) AS same").get(actual, expected).same, 1);
      assert.notEqual(actual.buffer, other.buffer);
      if (actual.length) { const first = other[0]; actual[0] ^= 0xff; assert.equal(other[0], first); }
    }
    assert.equal(cases.length, reference.cases.length);
    assert.deepEqual(digests, reference.sha256);
    console.log(JSON.stringify({ cases: cases.length, digests, authorSha256: authorHash, codecSha256: codecHash, oracle: "SQLite byte equality", ownership: "independent" }));
  } finally { db.close(); }
  process.exit(0);
}
const pins = await captureEnginePinsV1(origin, helper);
const pin = (path: string) => {
  const found = pins.find(item => item.url === new URL(path, origin).href);
  if (!found) throw new Error(`Missing benchmark pin: ${path}`);
  return found;
};
const { chromium } = await import(resolve("node_modules/playwright/index.mjs"));
const browser = await chromium.launch({ channel: "chrome" });
const db = new Database(":memory:");
try {
  const page = await browser.newPage();
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  await installEnginePinsV1(page, pins);
  const opened = await page.goto(new URL("./fixture.json", origin).href); assert.ok(opened?.ok());
  const result = await page.evaluate(async ({ sizes, trials, node, viewport, profile }) => {
    const graph = await import(new URL("./graph/framework_os_node_graph.js", location.href).href);
    const { sceneToSyncPack, encodePackValue } = await import(new URL("./scene-pack-helper.js", location.href).href);
    await graph.default();
    const samples = [], failures = [];
    for (const size of sizes) {
      const nodes = Array.from({ length: size }, (_, i) => ({ ...node, id: `node-${i}`, x: (i % 50) * 150, y: Math.floor(i / 50) * 150 }));
      const scene = { nodes, edges: [], viewport };
      let firstSelection: string[] | undefined;
      for (let trial = 0; trial < trials; trial++) {
        const session = new graph.GraphSession(); let phase = "setSize";
        try {
          session.setSize(1280, 800, 1);
          let coreMs: number | undefined, copyMs: number | undefined, direct: Uint8Array | undefined;
          if (profile) {
            phase = "direct Pack encode"; let mark = performance.now(); direct = encodePackValue(scene); coreMs = performance.now() - mark;
            phase = "typed array copy"; mark = performance.now(); const copy = new Uint8Array(direct); copyMs = performance.now() - mark;
            if (copy.length !== direct.length || !copy.every((value, i) => value === direct![i])) throw new Error("copy differs from Pack encoder output");
          }
          phase = "encode"; let start = performance.now();
          const bytes = sceneToSyncPack(scene); const encodeMs = performance.now() - start;
          if (direct && (direct.length !== bytes.length || !bytes.every((value, i) => value === direct![i]))) throw new Error("authored helper differs from direct encoder");
          phase = "syncFromScenePack"; start = performance.now();
          if (typeof session.syncFromScenePack !== "function") throw new Error("retained engine has no Pack entry");
          session.syncFromScenePack(bytes); const syncMs = performance.now() - start;
          phase = "selectAll"; start = performance.now(); session.selectAll(); const selectMs = performance.now() - start;
          phase = "selectedNodeIds"; start = performance.now(); const selected: string[] = session.selectedNodeIds(); const readbackMs = performance.now() - start;
          if (!Array.isArray(selected)) throw new TypeError("selection is not an array");
          firstSelection ??= selected;
          const stableOrder = selected.length === firstSelection.length && selected.every((id, i) => id === firstSelection[i]);
          samples.push({ size, trial, bytes: bytes.byteLength, encodeMs, coreMs, copyMs, syncMs, selectMs, readbackMs, stableOrder, selectedCount: selected.length, selected: trial === 0 ? selected : [] });
        } catch (error) { failures.push({ size, trial, phase, error: String(error) }); break; }
        finally { session.free(); }
      }
    }
    return { samples, failures };
  }, { sizes: profile ? scale.sizes.filter(size => size >= 2000) : scale.sizes, trials: scale.trials, node: fixture.scene.nodes[1], viewport: fixture.scene.viewport, profile });
  for (const size of (profile ? scale.sizes.filter(size => size >= 2000) : scale.sizes)) {
    const { ids } = db.query(`WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i+1 FROM n WHERE i+1<?1)
      SELECT json_group_array(id) AS ids FROM (SELECT 'node-' || i AS id FROM n ORDER BY i)`).get(size) as { ids: string };
    const runs = result.samples.filter(sample => sample.size === size);
    if (!runs.length) continue;
    assert.deepEqual(runs[0].selected, JSON.parse(ids));
    assert.equal(runs.length, scale.trials);
    assert.ok(runs.every(sample => sample.selectedCount === size && sample.stableOrder));
  }
  requireEnginePinHitsV1(pins);
  console.log(JSON.stringify({ chrome: browser.version(), authorSha256: authorHash, codecSha256: codecHash, fixtureSha256: pin("fixture.json").sha256, helperSha256: pin("scene-pack-helper.js").sha256, graphSha256: pin("graph/framework_os_node_graph.js").sha256, wasmSha256: pin("graph/framework_os_node_graph_bg.wasm").sha256, samples: result.samples.map(({ selected, ...measurements }) => measurements), failures: result.failures, errors }));
  assert.deepEqual(errors, []); assert.deepEqual(result.failures, []); assert.equal(result.samples.length, (profile ? scale.sizes.filter(size => size >= 2000).length : scale.sizes.length) * scale.trials);
} finally { db.close(); await browser.close(); }
