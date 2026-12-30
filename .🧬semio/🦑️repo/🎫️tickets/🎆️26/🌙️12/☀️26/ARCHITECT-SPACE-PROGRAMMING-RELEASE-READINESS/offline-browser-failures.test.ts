import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { OfflineResourceFailuresV1 } from "./offline-browser-failures.ts";
import fixture from "./offline-browser-failures.json" with { type: "json" };

test("offline events pair by engine, origin, URL and count", () => {
  const oracle = new Database(":memory:");
  oracle.run("CREATE TABLE events (rank INTEGER, kind TEXT, url TEXT, text TEXT, accepted INTEGER)");
  const insert = oracle.prepare("INSERT INTO events VALUES (?, ?, ?, ?, ?)");
  const unmatched = oracle.query<{ text: string }, []>(`
    WITH pairs AS (
      SELECT *, row_number() OVER (PARTITION BY kind, url ORDER BY rank) AS pair
      FROM events WHERE accepted = 1
    )
    SELECT console.text
    FROM pairs console
    LEFT JOIN pairs request
      ON request.kind = 'request' AND request.url = console.url AND request.pair = console.pair
    WHERE console.kind = 'console' AND request.rank IS NULL
    ORDER BY console.rank
  `);
  try {
    for (const [label, engine, events, rejected, messages] of fixture.cases as Array<
      [string, string, Array<["request" | "console", string, string]>, number[], string[]]
    >) {
      oracle.run("DELETE FROM events");
      const failures = new OfflineResourceFailuresV1(engine, fixture.origin);
      expect(events.flatMap(([kind, url, text], rank) => {
        insert.run(rank, kind, url, text, Number(!rejected.includes(rank)));
        return failures.record(kind, url, text) ? [] : [rank];
      }), label).toEqual(rejected);
      expect(unmatched.all().map(row => row.text), label).toEqual(messages);
      expect(failures.finish(), label).toEqual(messages);
      expect(failures.finish(), label).toEqual([]);
    }
  } finally { oracle.close(); }
});
