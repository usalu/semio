/** 🧮️ SQLite checks the shared typed snapshot ownership transitions. */
import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🧪️cases.json";

test("typed Arc denial, publication and cancellation retain the original value", () => {
  using db = new Database(":memory:");
  db.exec(`CREATE TABLE transitions (state TEXT, action TEXT, next TEXT, heap TEXT);
    INSERT INTO transitions VALUES
      ('value','shortAdvance','value','none'), ('value','advance','backing','allocate'),
      ('backing','shortAdvance','backing','none'), ('backing','advance','published','none'),
      ('backing','shortRelease','backing','none'), ('backing','release','value','release');`);
  const select = db.query<{ next: string; heap: string }, [string, string]>(
    "SELECT next,heap FROM transitions WHERE state=? AND action=?"
  );
  for (const row of fixture.cases) {
    let state = "value";
    const states = [], heap = [];
    for (const action of row.actions) {
      const transition = select.get(state, action);
      expect(transition).not.toBeNull();
      state = transition!.next;
      states.push(state);
      heap.push(transition!.heap);
    }
    expect(states).toEqual(row.states);
    expect(heap).toEqual(row.heap);
  }
});
