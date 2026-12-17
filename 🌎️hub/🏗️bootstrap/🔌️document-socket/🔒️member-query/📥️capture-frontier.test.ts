import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./📥️capture-frontier.json";

test("capture frontier matches the socket and snapshot", () => {
 const db = new Database(":memory:");
 try {
  const match = db.query("SELECT ?1='doc' AND ?2=?6 AND ?3=?7 AND ?4=?8 AND ?5=?9 AS accepted");
  for (const row of fixture.cases) {
   const genesis=row.id==="genesis";
   const actual=match.get(row.document,row.head,row.edit,row.commit,row.hash,genesis?0:3,genesis?"":"e1",genesis?0:2,genesis?0:7) as {accepted:number};
   expect(Boolean(actual.accepted),row.id).toBe(row.accepted);
  }
 } finally {db.close();}
});
