import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { photoTerminalEvidence } from "./photo-terminal-matcher.ts";
const token = (operation: bigint, generation: bigint, sequence: number) => ({ receiver: 1, operation, generation, sequence, attempt: 1 });
test("publication generation can advance from admitted generation", () => {
  const page = { token: token(64n, 1n, 3), lane: 10 };
  expect(photoTerminalEvidence(1, { operation: "64", generation: "0" }, [page], [page.token])).toEqual({ terminal: true, admissionGeneration: "0", terminalGeneration: "1", generationChanged: true });
});
test("terminal requires full exact acknowledgement and receiver", () => {
  const page = { token: token(65n, 1n, 1), lane: 10 };
  expect(photoTerminalEvidence(1, { operation: "65", generation: "1" }, [page], [token(65n, 2n, 1)]).terminal).toBe(false);
  expect(photoTerminalEvidence(2, { operation: "65", generation: "1" }, [page], [page.token]).terminal).toBe(false);
});
test("UI page and fault are not terminal success", () => {
  const page = { token: token(128n, 2n, 2), lane: 8 };
  expect(photoTerminalEvidence(1, { operation: "128", generation: "1" }, [page], [page.token]).terminal).toBe(false);
  expect(() => photoTerminalEvidence(1, { operation: "128", generation: "1" }, [{ ...page, lane: 11 }], [page.token])).toThrow("fault");
});

test("captured 8fee tokens match independent SQLite full-token join", async () => {
  const report = await Bun.file(new URL("./🧫️photo-terminal-matcher.json", import.meta.url)).json();
  const rows = report.admissions;
  const convert = (t: {receiver:number; operation:string; generation:string; sequence:number; attempt:number}) => ({ ...t, operation: BigInt(t.operation), generation: BigInt(t.generation) });
  const pages = report.pages.map((p: {token: Parameters<typeof convert>[0]; lane:number}) => ({ token: convert(p.token), lane: p.lane }));
  const acks = report.acks.map(convert);
  const db = new Database(":memory:");
  db.run("create table pages(receiver integer, op text, generation text, seq integer, attempt integer, lane integer)");
  db.run("create table acks(receiver integer, op text, generation text, seq integer, attempt integer)");
  for (const p of report.pages) db.run("insert into pages values(?,?,?,?,?,?)", [p.token.receiver,p.token.operation,p.token.generation,p.token.sequence,p.token.attempt,p.lane]);
  for (const a of report.acks) db.run("insert into acks values(?,?,?,?,?)", [a.receiver,a.operation,a.generation,a.sequence,a.attempt]);
  const query = db.query("select p.generation from pages p join acks a using(receiver,op,generation,seq,attempt) where p.receiver=? and p.op=? and p.lane=10");
  for (const row of rows) {
    const expected = query.all(1, row.operation) as {generation:string}[];
    const actual = photoTerminalEvidence(1, row, pages, acks);
    expect(expected).toHaveLength(1);
    expect(actual.terminalGeneration).toBe(expected[0]!.generation);
  }
  db.close();
});
