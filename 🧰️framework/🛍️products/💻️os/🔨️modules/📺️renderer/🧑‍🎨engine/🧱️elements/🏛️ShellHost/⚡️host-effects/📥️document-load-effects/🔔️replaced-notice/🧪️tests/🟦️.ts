import { describe, expect, test } from "bun:test";
import { isDeepStrictEqual } from "node:util";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };
import { offerReplacedUndoV1, replacedNoticeWordsV1, sameDocumentStateV1, type ReplacedNoticeActionV1, type ReplacingHistoryV1 } from "../🟦️.ts";

function offered(initial: ReplacingHistoryV1) {
  let history = initial;
  const listeners = new Set<() => void>();
  const seen = { message: "", action: undefined as ReplacedNoticeActionV1 | undefined, shown: false, undone: 0 };
  offerReplacedUndoV1({
    words: replacedNoticeWordsV1("tower.json", "Block 3D", "en"),
    history: () => history,
    subscribe: (listener) => { listeners.add(listener); return () => void listeners.delete(listener); },
    current: () => true,
    show: (message, action) => { Object.assign(seen, { message, action, shown: true }); return () => { seen.shown = false; }; },
    undo: () => { seen.undone += 1; },
  });
  return { seen, listeners, change: (next: ReplacingHistoryV1) => { history = next; for (const listener of [...listeners]) listener(); } };
}

describe("the notice after an import replaced a document", () => {
  test("names the file and the document in each language", () => {
    for (const row of fixture.words) expect(replacedNoticeWordsV1(row.file, row.document, row.locale)).toEqual({ message: row.message, undo: row.undo });
  });
  test("Undo takes back exactly one step, however often it is pressed", () => {
    const notice = offered(fixture.imported);
    expect(notice.seen.message).toBe(fixture.words[0]!.message);
    notice.seen.action!.run();
    notice.seen.action!.run();
    expect(notice.seen.undone).toBe(1);
    expect(notice.seen.shown).toBe(false);
    expect(notice.listeners.size).toBe(0);
  });
  test("an unrelated history publication keeps it", () => {
    const notice = offered(fixture.imported);
    notice.change(structuredClone(fixture.imported));
    expect(notice.seen.shown).toBe(true);
  });
  for (const row of fixture.later) test(`is withdrawn after ${row.name} and undoes nothing`, () => {
    expect(isDeepStrictEqual(row.history, fixture.imported)).toBe(false);
    const notice = offered(fixture.imported);
    const entries: Record<string, ReplacingHistoryV1["entries"][string]> = {};
    for (const [id, entry] of Object.entries(row.history.entries)) if (entry !== undefined) entries[id] = entry;
    notice.change({ ...row.history, entries });
    expect(notice.seen.shown).toBe(false);
    notice.seen.action!.run();
    expect(notice.seen.undone).toBe(0);
  });
  test("is not offered without a step to take back", () => {
    expect(offered({ canUndo: false, entries: {} }).seen.action).toBeUndefined();
  });
  test("compares document states by their bytes", () => {
    for (const [left, right] of [[[1, 2], [1, 2]], [[1, 2], [1, 3]], [[1], [1, 2]]]) expect(sameDocumentStateV1(left!, new Uint8Array(right!))).toBe(isDeepStrictEqual(left, right));
  });
});
