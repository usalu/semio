import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { createBrowserArchiveLaneV1 } from "../🟦️.ts";
import cases from "./overlap.json" with { type: "json" };
import schema from "./overlap.schema.json" with { type: "json" };

const flush = async () => { for (let i = 0; i < 8; i++) await Promise.resolve(); };
const fixture = () => {
  const listeners = new Set<(event: { id: string; revision: number | null }) => void>();
  const store = {
    read: async () => ({ revision: 7, bytes: new Uint8Array([1]) }),
    subscribe: (listener: (event: { id: string; revision: number | null }) => void) => {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
  };
  const lane = createBrowserArchiveLaneV1(async () => store as never);
  const emit = (revision: number) => { for (const listener of [...listeners]) listener({ id: "drawing", revision }); };
  return { lane, listeners, emit };
};

test("a closing watcher preserves an overlapping same-document watcher", async () => {
  const { lane, listeners, emit } = fixture();
  const old = new AbortController(), next = new AbortController(), events: string[] = [];
  await lane.request("drawing");
  lane.watch("drawing", () => {}, old.signal);
  lane.watch("drawing", () => events.push("changed"), next.signal);
  await flush();
  old.abort();
  expect(listeners.size).toBe(1);
  emit(7);
  expect(events).toEqual([]);
  emit(8);
  expect(events).toEqual(["changed"]);
  next.abort();
  expect(listeners.size).toBe(0);
});

test("watcher overlap vectors match an independent count", async () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      const { lane, listeners } = fixture();
      const old = new AbortController(), next = new AbortController();
      lane.watch("drawing", () => {}, old.signal);
      lane.watch("drawing", () => {}, next.signal);
      await flush();
      if (row.oldAbort) old.abort();
      if (row.nextAbort) next.abort();
      const expected = db.query("SELECT (NOT ?1) + (NOT ?2) AS active").get(+row.oldAbort, +row.nextAbort) as { active: number };
      expect(expected.active).toBe(row.expected);
      expect(listeners.size).toBe(row.expected);
      old.abort();
      next.abort();
    }
  } finally { db.close(); }
});
