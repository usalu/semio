import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import iconv from "iconv-lite";
import vectors from "./bim-pane-wire-unicode.vectors.json";

const dir = new URL("./🗑️generated/bim-pane-wire-unicode-stage/", import.meta.url);
const compile = (source: string) => "data:text/javascript;base64," +
    Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(source)).toString("base64");

test("exact frozen pane boundaries keep both routes gated and reject lossy Unicode identities", async () => {
    const bytes = readFileSync(new URL("review.json", dir));
    expect(Bun.SHA256.hash(bytes, "hex")).toBe("93c497f819a61ed7e8d2ddbcc55c7d5076536b133cbb33c135619962e9461fb1");
    const rows = new Map<string, string>(JSON.parse(bytes.toString()).changes.map(({ path, after }: { path: string; after: string }) => {
        const source = readFileSync(new URL(after, dir));
        expect(Bun.SHA256.hash(source, "hex")).toBe(after);
        return [path.split("/").at(-1)!, source.toString()];
    }));
    const helper = compile(rows.get("pane-wire-text.ts")!);
    const { paneWireText } = await import(helper);
    for (const [label, value, limit, expected] of vectors as [string, string, number, boolean][]) {
        const encoded = iconv.encode(value, "utf8");
        expect(encoded.length > 0 && encoded.length <= limit && iconv.decode(encoded, "utf8") === value, label).toBe(expected);
        expect(paneWireText(value, limit), label).toBe(expected);
    }
    const life = rows.get("pane-lifecycle.ts")!;
    expect(life).toContain("const PANE_LIFECYCLE_POLL_ENABLED = false;");
    const refresh = rows.get("pane-refresh.ts")!;
    expect(refresh).toMatch(/PANE_REFRESH[^\n]*= false;/);
    for (const source of [life, refresh]) expect(source).toContain('import { paneWireText as text } from "./pane-wire-text.ts";');

    const { bindPaneLifecyclePoll } = await import(compile(life.replace('"./pane-wire-text.ts"', JSON.stringify(helper))));
    const lifetime = { activationGeneration: 1n, instanceId: 3, guestLifetime: 1n };
    const owner = { child: {}, scope: { spaceId: "space", documentId: "document" }, clientInstanceId: "c", activationGeneration: "1", instanceId: 3, lifetime };
    const mount = { session: "s", sequence: 1, type: "mount", windowId: "🧱", kind: "plan", incarnation: "k" };
    expect(() => bindPaneLifecyclePoll({ ...owner, mount }, mount, {}, {}, () => {})).not.toThrow();
    const lossy = { ...mount, windowId: "\ud800" };
    expect(() => bindPaneLifecyclePoll({ ...owner, mount: lossy }, lossy, {}, {}, () => {})).toThrow("pane-lifecycle-invalid-owner");
    const { createPaneRefreshEvent } = await import(compile(refresh.replace('"./pane-wire-text.ts"', JSON.stringify(helper))));
    const request = { lifetime, transitionSequence: 1n, paneEpoch: 1n, refreshId: 2n, windowId: mount.windowId, windowKindId: mount.kind };
    const surface = { instance: 3, surface: mount.windowId };
    const state = { surface, bodyKey: "body", viewState: new Uint8Array() };
    const visible = (val: typeof state) => ({ tag: "surface-visible", val });
    expect(() => createPaneRefreshEvent(request, visible(state), { ...owner, mount, paneEpoch: 1n })).not.toThrow();
    expect(() => createPaneRefreshEvent(request, visible({ ...state, bodyKey: "\udc00" }), { ...owner, mount, paneEpoch: 1n })).toThrow("pane-refresh-owner-mismatch");
    expect(() => createPaneRefreshEvent({ ...request, windowId: lossy.windowId }, visible({ ...state, surface: { ...surface, surface: lossy.windowId } }), { ...owner, mount: lossy, paneEpoch: 1n })).toThrow("pane-refresh-owner-mismatch");
});
