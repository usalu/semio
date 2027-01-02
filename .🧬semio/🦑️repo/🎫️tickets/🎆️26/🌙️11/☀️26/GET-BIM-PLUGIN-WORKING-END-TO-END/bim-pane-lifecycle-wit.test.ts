import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Parser from "web-tree-sitter";

type Row = { path: string; after: string };
function readLayer(name: string, pin: string) {
    const dir = new URL("./🗑️generated/" + name + "/", import.meta.url);
    const review = readFileSync(new URL("review.json", dir));
    expect(Bun.SHA256.hash(review, "hex")).toBe(pin);
    return new Map<string, string>(JSON.parse(review.toString()).changes.map(({ path, after }: Row) => {
        const bytes = readFileSync(new URL(after, dir));
        expect(Bun.SHA256.hash(bytes, "hex")).toBe(after);
        return [path, bytes.toString()];
    }));
}

test("exact lifecycle poll WIT and Worker agree on event, return field, variants and ownership fields", () => {
    const wit = readLayer("bim-pane-lifecycle-wit-stage", "f8fd3d920f69a5a4d97ff836441ac2b98190ccf2a09fb4e72116915804df9497");
    const worker = readLayer("bim-pane-lifecycle-poll-port-stage", "155bb2e60d1d1ebaa2156bccfd4b5ad64dac6f954df70a52feac0fd5362e960e");
    const contract = [...wit.entries()].find(([path]) => path.endsWith("📜️pane-poll-lifecycle.wit"))![1];
    const events = [...wit.entries()].find(([path]) => path.endsWith("📜️events.wit"))![1];
    const result = [...wit.entries()].find(([path]) => path.endsWith("📜️reactor.wit"))![1];
    const port = [...worker.entries()].find(([path]) => path.endsWith("pane-lifecycle.ts"))![1];
    expect(events).toContain("pane-poll-lifecycle(pane-poll-input)");
    expect(port).toContain('tag:"pane-poll-lifecycle"');
    expect(result).toContain("pane-lifecycle-outcome: option<pane-lifecycle-outcome>");
    expect(port).toContain("result.paneLifecycleOutcome");
    const input = contract.split("record pane-poll-input {")[1].split("}")[0];
    const fields = [...input.matchAll(/([a-z-]+):\s*\w+/g)].map(([, field]) =>
        field.replace(/-([a-z])/g, (_, letter: string) => letter.toUpperCase()));
    expect(fields).toEqual(["lifetime", "transitionSequence", "paneEpoch", "windowId", "windowKindId", "kind"]);
    expect(port).toContain(JSON.stringify(fields));
    expect(contract).toContain("enum pane-poll-kind { committed-mount, retired }");
    expect(port).toContain('"committed-mount":"retired"');
    expect(port).toContain("const PANE_LIFECYCLE_POLL_ENABLED = false;");
    expect([...contract.matchAll(/(applied|rejected|pending)\(pane-poll-input\)/g)].map(match => match[1]))
        .toEqual(["applied", "rejected", "pending"]);
});

test("bounded disabled lifecycle input cannot enter the guest event queue or produce a receipt", async () => {
    const wit = readLayer("bim-pane-lifecycle-wit-stage", "f8fd3d920f69a5a4d97ff836441ac2b98190ccf2a09fb4e72116915804df9497");
    const bridge = [...wit.entries()].find(([path]) => path.endsWith("🪢️bridge/🦀️.rs"))![1];
    const bound = bridge.indexOf("if events.len() > 1");
    const gate = bridge.indexOf("pane lifecycle poll ingress disabled");
    const queue = bridge.indexOf("PENDING_EVENTS.with", gate);
    expect(bound).toBeGreaterThan(0);
    expect(gate).toBeGreaterThan(bound);
    expect(queue).toBeGreaterThan(gate);
    expect(bridge).toContain("pane_lifecycle_outcome: None,");
    expect(bridge).toContain("pane_render_outcome: result.pane_render_outcome.as_ref().map(kernel_pane_render_to_wit)");
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
    const tree = parser.parse(bridge);
    expect(tree?.rootNode.hasError()).toBe(false);
    tree?.delete();
});
