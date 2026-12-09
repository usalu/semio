import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./connected-pdf-fresh.json";
import { withFreshConnectedSourceV1, requireFreshConnectedRequestV1 } from "./connected-pdf-fresh.ts";

test("fresh connected source holds through the full run and propagates failure", async () => {
 const db = new Database(":memory:");
 try {
  db.exec("create table events(case_id text,position integer,event text)");
  for (const row of fixture.cases) {
   const controller = new AbortController(), events: string[] = [], failure = Error(row.id);
   if (row.outcome === "cancelled") controller.abort(failure);
   const capture = async (_request: unknown, body: (snapshot: {root: string; digest: string}) => Promise<string>) => {
    events.push("capture");
    try { return await body({ root: "/sealed-source", digest: "sha256:test" }); } finally { events.push("release"); }
   };
   const run = async (source: string) => {
    expect(source).toBe("/sealed-source");
    events.push("run-held");
    if (row.outcome === "failure") throw failure;
    return "done";
   };
   const result = withFreshConnectedSourceV1("/workspace", controller.signal, run, capture as never);
   if (row.outcome === "success") expect(await result).toBe("done"); else await expect(result).rejects.toBe(failure);
   events.forEach((event, position) => db.query("insert into events values (?,?,?)").run(row.id, position, event));
   expect(db.query("select event from events where case_id=? order by position").all(row.id).map((value: any) => value.event)).toEqual(row.events);
  }
  expect(() => requireFreshConnectedRequestV1([], {})).not.toThrow();
  for (const env of [{ PDF_CONNECTED_SOURCE_ROOT: "/old" }, { PDF_CONNECTED_SNAPSHOT_SOURCES: "1" }]) expect(() => requireFreshConnectedRequestV1([], env)).toThrow();
  expect(() => requireFreshConnectedRequestV1(["--auth-only"], {})).toThrow();
 } finally { db.close(); }
});
