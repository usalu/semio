import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

const stage = new URL("./🗑️generated/bim-pane-disabled-result-gate-stage/", import.meta.url);
const compile = (source: string) => "data:text/javascript;base64," +
    Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(source)).toString("base64");
function frozen(suffix: string) {
    const review = readFileSync(new URL("review.json", stage));
    expect(Bun.SHA256.hash(review, "hex")).toBe("372024cf08dc777459d2835c0e04d787fcb83fd554d433710e47131867af134f");
    const row = JSON.parse(review.toString()).changes.find((entry: { path: string }) => entry.path.endsWith(suffix));
    const bytes = readFileSync(new URL(row.after, stage));
    expect(Bun.SHA256.hash(bytes, "hex")).toBe(row.after);
    return bytes.toString();
}
test("a disabled guest lifecycle result cannot affect ordinary browser poll processing", async () => {
    const text = compile(readFileSync(new URL("./bim-pane-wire-text.ts", import.meta.url), "utf8"));
    const helper = compile(frozen("/pane-lifecycle.ts").replace('"./pane-wire-text.ts"', JSON.stringify(text)));
    const source = frozen("/🛤️poll-lanes/🟦️.ts");
    const immutable = readFileSync(new URL("./🗑️generated/bim-candidate-source-1625.json", import.meta.url));
    expect(Bun.SHA256.hash(immutable, "hex")).toBe("94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
    const original = readFileSync(JSON.parse(immutable.toString()).root + "/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧩️actor-wire-helpers/🟦️.ts");
    expect(Bun.SHA256.hash(original, "hex")).toBe("857b22dfa280226e9933a042c94cccdc764eb49b232062b76399da1159329ade");
    const browserActorWire = ["browserActorRecord", "browserActorTurnResult"].map(name => {
        const s = original.toString();
        const start = s.indexOf("export function " + name + "(");
        expect(start).toBeGreaterThan(0);
        return s.slice(start, s.indexOf("\n}", start) + 2);
    }).join("\n");
    const polling = source.slice(source.indexOf("  private invokeWithPages("), source.indexOf("  private invokeJobs("));
    const entry = source.slice(source.indexOf("  invokePoll(child:"), source.indexOf("  invokeCommandPage("));
    const { Lane } = await import(compile(`
      import {assertPaneLifecyclePollAllowed, assertPaneLifecycleResultAllowed} from ${JSON.stringify(helper)};
      const assertPaneRefreshPollAllowed=()=>{},browserActorTurnShape=()=>({}),naturalSourceReceiptV1=()=>({ingress:17});
      ${browserActorWire}
      export class Lane { constructor(readonly session){} ${polling} ${entry} }
    `));
    let value: unknown, receipts = 0;
    const child = { invoke: async () => ({ status: { tag: "idle" }, paneLifecycleOutcome: value }) };
    const session = { child, closed: false, pollTail: Promise.resolve(), naturalSourceReceipts: { keep: () => { receipts++; } } };
    const lane = new Lane(session);
    using db = new Database(":memory:");
    const oracle = db.query("SELECT ? IS NULL AS allowed");
    for (const [present, outcome] of [[false, undefined], [false, null], [true, false], [true, {}], [true, { tag: "applied", val: {} }]] as const) {
        value = outcome;
        expect(oracle.get(present ? "present" : null)).toEqual({ allowed: present ? 0 : 1 });
        const result = lane.invokePoll(child, [{ tag: "wake" }], null, () => {});
        if (present) await expect(result).rejects.toThrow("pane-lifecycle-result-disabled");
        else await expect(result).resolves.toEqual({ status: { tag: "idle" }, paneLifecycleOutcome: outcome });
    }
    expect(receipts).toBe(2);
    value = undefined;
    await expect(lane.invokePoll(child, [], null, () => {})).resolves.toEqual({ status: { tag: "idle" }, paneLifecycleOutcome: undefined });
    expect(receipts).toBe(3);
});

test("Wasmtime clears staged buffers and rejects unexpected lifecycle output before applying it", async () => {
    const rust = frozen("/🗂️wasmtime-guest-runtime-and-codec-dispatch/🦀️.rs");
    const check = rust.indexOf("if wit_turn_result.pane_lifecycle_outcome.is_some()");
    const effects = rust.indexOf("let mut effects", check);
    const patches = rust.indexOf("wit_ui_patches_to_kernel", check);
    expect(check).toBeGreaterThan(0);
    expect(rust.lastIndexOf("std::mem::take(&mut store.data_mut().emit_sink)", check)).toBeGreaterThan(0);
    expect(rust.lastIndexOf("std::mem::take(&mut store.data_mut().emit_patch_sink)", check)).toBeGreaterThan(0);
    expect(effects).toBeGreaterThan(check);
    expect(patches).toBeGreaterThan(effects);
    expect(rust.slice(check, effects)).toContain('return Err(TurnFault::Trapped("pane lifecycle result disabled".into()));');
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
    const tree = parser.parse("fn check_output() -> Result<(), TurnFault> {\n" + rust.slice(check, effects) + "\nOk(()) }");
    expect(tree?.rootNode.hasError()).toBe(false);
    tree?.delete();
});
