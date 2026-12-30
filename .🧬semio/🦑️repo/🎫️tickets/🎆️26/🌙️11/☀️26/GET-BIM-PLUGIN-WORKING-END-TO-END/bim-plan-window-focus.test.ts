import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import vectors from "./bim-plan-window-focus.vectors.json" with { type: "json" };
import assert from "node:assert/strict";

type State = { windows: { id: string; kind: string }[]; recent: string[] };
function reconcileWindowsV1(state: State, windows: State["windows"]): State {
  const ids = new Set<string>();
  for (const window of windows) {
    assert.ok(window.id && window.kind && !ids.has(window.id));
    ids.add(window.id);
  }
  const seen = new Set<string>();
  return { windows: windows.map(window => ({ ...window })), recent: state.recent.filter(id => ids.has(id) && !seen.has(id) && !!seen.add(id)) };
}
function focusWindowV1(state: State, id: string): State {
  assert.ok(state.windows.some(window => window.id === id));
  return { ...state, recent: [id, ...state.recent.filter(value => value !== id)] };
}
function selectWindowV1(state: State, kind: string): string | null {
  const windows = state.windows.filter(window => window.kind === kind);
  return state.recent.find(id => windows.some(window => window.id === id)) ?? (windows.length === 1 ? windows[0].id : null);
}

test("plan focus selection follows the session's open windows", () => {
  const db = new Database(":memory:");
  try {
    for (const row of vectors) {
      const state = reconcileWindowsV1({ windows: [], recent: row.recent }, row.windows);
      db.exec("CREATE TABLE windows (id TEXT, kind TEXT, rank INTEGER)");
      for (const w of row.windows) db.query("INSERT INTO windows VALUES (?, ?, ?)").run(w.id, w.kind, row.recent.includes(w.id) ? row.recent.indexOf(w.id) : null);
      const expected = db.query("SELECT COALESCE((SELECT id FROM windows WHERE kind=?1 AND rank IS NOT NULL ORDER BY rank LIMIT 1), (SELECT MIN(id) FROM windows WHERE kind=?1 HAVING COUNT(*)=1)) AS id").get(row.kind) as { id: string | null };
      expect(expected.id, row.name).toBe(row.expected);
      expect(selectWindowV1(state, row.kind), row.name).toBe(expected.id);
      db.exec("DROP TABLE windows");
    }
    const roster = [{ id: "p1", kind: "plan" }, { id: "p2", kind: "plan" }, { id: "s", kind: "sheet" }];
    let alice = reconcileWindowsV1({ windows: [], recent: [] }, roster);
    let bob = reconcileWindowsV1({ windows: [], recent: [] }, roster);
    alice = focusWindowV1(focusWindowV1(alice, "p2"), "s");
    bob = focusWindowV1(focusWindowV1(bob, "p1"), "s");
    expect(selectWindowV1(alice, "plan")).toBe("p2");
    expect(selectWindowV1(bob, "plan")).toBe("p1");
    alice = reconcileWindowsV1(alice, roster.filter(w => w.id !== "p2"));
    expect(selectWindowV1(alice, "plan")).toBe("p1");
    expect(() => focusWindowV1(alice, "p2")).toThrow();
    expect(() => reconcileWindowsV1(alice, [roster[0], roster[0]])).toThrow();
  } finally { db.close(); }
});
