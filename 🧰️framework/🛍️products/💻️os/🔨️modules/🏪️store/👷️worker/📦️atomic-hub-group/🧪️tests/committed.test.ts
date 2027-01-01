/** 🧪️ A group whose acknowledgement was lost leaves the queue once the hub's log shows all of it; `bun:sqlite` picks the same groups. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";

import type { ArtifactState } from "../../🧾️document-state/🟦️.ts";
import { atomicHubRows, outgoing, selectCommittedAtomicHubRows } from "../🚿️queue/🟦️.ts";
import cases from "./committed.json" with { type: "json" };

test("only groups committed whole are taken, and the flight of the head ends", () => {
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      const state = { exactLocalEnvelopes: new WeakMap() } as unknown as ArtifactState;
      const queue = row.queue.map(group => ({ editId: group.editId, parts: [], rows: group.rows.map(id => ({ id }) as never) }));
      outgoing.set(state, { assembly: null, queue, heldBytes: 0, heldMessages: 0, flight: { id: 1, socket: {} as WebSocket }, retry: null, refused: false });
      db.run("drop table if exists part");
      db.run("create table part(edit text, row text)");
      for (const group of row.queue) for (const id of group.rows) db.run("insert into part values (?, ?)", [group.editId, id]);
      const whole = db.query(`select row from part where edit in (select edit from part group by edit having sum(row in (select value from json_each(?1))) = count(*))`).all(JSON.stringify(row.committed)) as { row: string }[];
      expect(whole.map(found => found.row), row.name).toEqual(row.taken);
      const selected = selectCommittedAtomicHubRows(state, new Set(row.committed));
      expect(selected.rows.map(found => found.id), row.name).toEqual(row.taken);
      expect(atomicHubRows(state).map(found => found.id), row.name).toEqual(row.queue.flatMap(group => group.rows));
      selected.take();
      expect(atomicHubRows(state).map(found => found.id), row.name).toEqual(row.queue.flatMap(group => group.rows).filter(id => !row.taken.includes(id)));
      expect(outgoing.get(state)!.flight === null, row.name).toBe(row.flightEnds);
    }
  } finally {
    db.close();
  }
});
