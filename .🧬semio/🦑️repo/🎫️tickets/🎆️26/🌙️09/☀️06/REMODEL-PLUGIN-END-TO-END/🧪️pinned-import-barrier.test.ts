import { expect, test } from "bun:test";
import { waitForImportTerminal } from "./pinned-import-barrier.ts";
type Event = { operation: bigint; lane: "terminal" | "fault" };
function fixture() {
 let terminal = (_: Event) => {}, completion = (_: { operation: bigint; fault?: unknown }) => {};
 const signal = new AbortController(); let ran = 0;
 const start = () => waitForImportTerminal({ signal: signal.signal, current: () => true, subscribeTerminal: cb => { terminal = cb; return () => {}; }, subscribeCompletion: cb => { completion = cb; return () => {}; }, dispatch: async admit => { ran++; admit(64n); }, timeoutMs: 100 });
 return { start, signal, terminal: (e: Event) => terminal(e), completion: (operation: bigint, fault?: unknown) => completion({ operation, fault }), count: () => ran };
}
test("waits for both completion and post-ack terminal", async () => { const f = fixture(); let done = false; const p = f.start().then(() => { done = true; }); f.completion(64n); await Promise.resolve(); expect(done).toBe(false); f.terminal({ operation: 64n, lane: "terminal" }); await p; expect(done).toBe(true); });
test("unrelated operation, abort, and fault do not release success", async () => { const f = fixture(); const p = f.start(); f.terminal({ operation: 65n, lane: "terminal" }); f.completion(64n); f.signal.abort(new Error("aborted")); await expect(p).rejects.toThrow("aborted"); const g = fixture(); const q = g.start(); g.terminal({ operation: 64n, lane: "fault" }); await expect(q).rejects.toThrow("fault"); });
test("lost terminal refuses rather than resolving", async () => { const f = fixture(); const p = f.start(); f.completion(64n); await expect(p).rejects.toThrow("timeout"); });

test("early terminal and completion survive until operation admission", async () => {
 let t = (_: { operation: bigint; lane: "terminal" | "fault" }) => {}, c = (_: { operation: bigint }) => {};
 await waitForImportTerminal({ signal: new AbortController().signal, current: () => true, subscribeTerminal: cb => { t = cb; return () => {}; }, subscribeCompletion: cb => { c = cb; return () => {}; }, dispatch: async admit => { t({ operation: 9n, lane: "terminal" }); c({ operation: 9n }); admit(9n); }, timeoutMs: 100 });
});
test("nonfinal chunk returns only after a real no-operation response", async () => {
 const common = { signal: new AbortController().signal, current: () => true, subscribeTerminal: (_: unknown) => () => {}, subscribeCompletion: (_: unknown) => () => {}, timeoutMs: 100 };
 await waitForImportTerminal({ ...common, dispatch: async admit => admit(undefined) });
 await expect(waitForImportTerminal({ ...common, dispatch: async () => {} })).rejects.toThrow("missing-admission");
});
