import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️local-recovery.json" with { type: "json" };
import { runLocalRecoveryV1, selectLocalRecoveryTargetV1 } from "./📜️local-recovery.mjs";

test("local recovery target follows the actual primary route and rejects ambiguous or invalid split records", () => {
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const selected = selectLocalRecoveryTargetV1({ version: 1, entries: ["/assets/main.js"], files: row.files });
      const oracle = db.query("select case when json_array_length(json(?))=0 then 'direct' else 'split' end kind").get(JSON.stringify(row.files)) as { kind: string };
      expect(selected.kind).toBe(oracle.kind);
      expect(selected.kind).toBe(row.kind);
      expect(selected.path).toBe(row.kind === "direct" ? fixture.core : row.files[0]!.parts[0]!.path);
    }
    const split = fixture.cases[1]!.files[0]!;
    expect(() => selectLocalRecoveryTargetV1({ version: 1, files: [split, split], entries: ["/a.js"] })).toThrow();
    expect(() => selectLocalRecoveryTargetV1({ version: 1, files: [{ ...split, parts: [{ path: "/semio-parts/other.gzpart", bytes: 1 }] }], entries: ["/a.js"] })).toThrow();
    expect(() => selectLocalRecoveryTargetV1({ version: 1, files: [{ ...split, encoding: "gzip" }], entries: ["/a.js"] })).toThrow();
  } finally { db.close(); }
});

test("recovery requires a faulted request, the real failure message, retry and ready, and closes its context", async () => {
  for (const hit of [true, false]) {
    let handler: any, match: any, closed = false, retried = false, ready = false;
    const retry = { waitFor: async () => {}, click: async () => { retried = true; } };
    const alert = { waitFor: async () => {}, innerText: async () => "The app could not be started.", getByRole: () => retry };
    const page = {
      goto: async () => { const url = new URL("http://127.0.0.1:1234" + fixture.core); if (hit && match(url)) await handler({ fulfill: async () => {}, continue: async () => {} }); },
      waitForNavigation: async () => {},
      locator: (selector: string) => selector === "#semio-loader[role=alert]" ? alert : selector === "#semio-loader" ? { waitFor: async () => { expect(retried).toBe(true); } } : { first: () => ({ waitFor: async () => { ready = true; } }) },
    };
    const context = { route: async (predicate: any, callback: any) => { match = predicate; handler = callback; }, newPage: async () => page, close: async () => { closed = true; } };
    const browser = { newContext: async () => context };
    const run = runLocalRecoveryV1({ browser, base: "http://127.0.0.1:1234/", manifest: { version: 1, entries: ["/a.js"], files: [] } });
    if (hit) { const result = await run; expect(result.hits).toBe(1); expect(result.recovered).toBe(true); expect(ready).toBe(true); }
    else { await expect(run).rejects.toThrow("No primary core request"); expect(retried).toBe(false); }
    expect(closed).toBe(true);
  }
});
