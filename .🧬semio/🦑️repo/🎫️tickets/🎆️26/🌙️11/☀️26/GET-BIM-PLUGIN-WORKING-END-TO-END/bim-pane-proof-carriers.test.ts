import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import Parser from "web-tree-sitter";
import { resolve } from "node:path";
import vectors from "./bim-pane-proof-carriers.vectors.json";

const dir = new URL("./🗑️generated/", import.meta.url);
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
type Row = { path: string; before: string | null; after: string };
function load(stage: string, pin: string) {
  const folder = new URL(stage + "/", dir);
  const bytes = readFileSync(new URL("review.json", folder));
  expect(sha(bytes)).toBe(pin);
  const review = JSON.parse(bytes.toString()) as { changes: Row[] };
  function read(suffix: string) {
    const row = review.changes.find(row => row.path.endsWith(suffix))!;
    const object = readFileSync(new URL(row.after, folder));
    expect(sha(object)).toBe(row.after);
    return object.toString();
  }
  return { review, read };
}
const browser = load("bim-pane-proof-carriers-stage", "0b1745652425e26ee3addc53f5c65f451463a760ebcb13441ae9192781055b94");
const native = load("bim-pane-native-turn-reviewed-stage", "2bf7ac5e8115ac964a607dd75f243be3d0fea5a438ec99ea6d213c20ba9fffe1");
const compile = (source: string) => import("data:text/javascript;base64," +
  Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(source)).toString("base64"));
function routine(source: string, marker: string) {
  const start = source.indexOf(marker);
  const end = source.indexOf("\n}\n", start);
  expect(start).toBeGreaterThan(-1);
  expect(end).toBeGreaterThan(start);
  return source.slice(start, end + 2);
}

test("host and generated Worker keep turns containing a render proof even when there is no patch", async () => {
  const shim = browser.read("/🚦️request-beats-and-drive-pacing/🟦️.ts");
  const typed = browser.read("/🚚️more-work-drive/🟦️.ts");
  const { shardTurnCarriesNothing } = await compile("export " + routine(shim, "function shardTurnCarriesNothing("));
  const { shardTurnCarriesNothingV1 } = await compile(
    "const isIdleIngress = value => value?.tag === 'idle'; const isHeldCommandIngress = () => false;\nexport " +
    routine(typed, "function shardTurnCarriesNothingV1("));
  const db = new Database(":memory:");
  try {
    const query = db.query("SELECT json_type(?) = 'null' AS quiet");
    for (const row of vectors) {
      const idle = { uiPatches: [], effects: [], presence: [], commandIngress: { tag: "idle" }, coldPairIngress: { tag: "idle" }, paneRenderOutcome: row.carrier };
      expect(shardTurnCarriesNothing(idle, false), row.name).toBe(row.quiet);
      expect(shardTurnCarriesNothingV1(idle, false), row.name).toBe(row.quiet);
      expect(query.get(JSON.stringify(row.carrier)), row.name).toEqual({ quiet: Number(row.quiet) });
    }
  } finally { db.close(); }
});

test("host turn coercion preserves the exact render-proof carrier and its raw result", async () => {
  const text = browser.read("/🖼️wire-turn/🔖️turn-result/🟦️.ts");
  const { coerceTurnResult } = await compile("const parseWitColdPairIngressStatus = value => value; const wireHostEffect = value => value;\nexport " + routine(text, "function coerceTurnResult("));
  const paneRenderOutcome = { tag: "unchanged", val: { patchReceipt: { patchSequence: 0xffffffffffffffffn } } };
  const raw = { paneRenderOutcome, uiPatches: [], effects: [], commandIngress: { tag: "idle" }, coldPairIngress: { tag: "idle" } };
  const result = coerceTurnResult(raw);
  expect(result.paneRenderOutcome).toBe(paneRenderOutcome);
  expect(result.original).toBe(raw);
});

test("native Rust turn layers declare and preserve the same pane-result variant", async () => {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  const source = JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json", dir), "utf8"));
  function diagnostics(source: string) {
    const tree = parser.parse(source)!;
    const errors: string[] = [];
    function walk(node: typeof tree.rootNode) {
      if (node.type === "ERROR" || node.isMissing()) errors.push(node.text);
      else if (node.hasError()) for (const child of node.children) walk(child);
    }
    walk(tree.rootNode);
    tree.delete();
    return errors;
  }
  for (const row of native.review.changes) {
    const bytes = readFileSync(new URL("bim-pane-native-turn-reviewed-stage/" + row.after, dir));
    expect(sha(bytes)).toBe(row.after);
    const preimage = row.before === null ? null : readFileSync(source.root + "/" + row.path);
    if (preimage) expect(sha(preimage)).toBe(row.before);
    expect(diagnostics(bytes.toString()), row.path).toEqual(preimage ? diagnostics(preimage.toString()) : []);
  }
  expect(native.read("/🎠️kernel/🦀️.rs")).toContain("pub pane_render_outcome: Option<PaneRenderOutcome>");
  expect(native.read("/🎠️kernel/📤️return/🔤️json/🎠️kernel/🦀️.rs")).toContain('tag = "tag", content = "val"');
  expect(native.read("/📤️turn-output/🌀️turn-result.rs")).toContain("inline_and_generic_encoders_carry_the_same_pane_render_outcome");
  expect(native.read("/🪢️bridge/🦀️.rs")).toContain("pane_render_outcome: result.pane_render_outcome.as_ref().map(kernel_pane_render_to_wit)");
  expect(native.read("/🗂️wasmtime-guest-runtime-and-codec-dispatch/🦀️.rs")).toContain("wit_turn_result.pane_render_outcome.map(wit_pane_render_to_kernel)");
  expect(native.read("/🔗️wit-bindings/🔀️conversion/🦀️.rs")).toContain("pub fn wit_pane_render_to_kernel");
  parser.delete();
});
