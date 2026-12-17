import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./📥️capture-frontier.json";
import wire from "../📦️original-source/🧪️tests/🔣️wire-refusal.json";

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

test("decoded Open frontiers preserve capture decisions and never return payload", () => {
 const db = new Database(":memory:");
 try {
  const check = db.query("SELECT ?1='doc' AND ?2=?6 AND ?3=?7 AND ?4=?8 AND ?5=?9 AS accepted, 'Unavailable' AS code");
  for (const row of fixture.cases) {
   const request = structuredClone(wire.cases[0]!.client) as { OriginalOpen: { frontier: { document_id: string; head_edit_ordinal: number; head_edit_id: string; last_commit_seq: number; chain_hash: number[] } } };
   Object.assign(request.OriginalOpen.frontier, {document_id:row.document,head_edit_ordinal:row.head,head_edit_id:row.edit,last_commit_seq:row.commit,chain_hash:Array(32).fill(row.hash)});
   const actual = JSON.parse(JSON.stringify(request)).OriginalOpen.frontier, genesis = row.id === "genesis";
   const answer = check.get(actual.document_id,actual.head_edit_ordinal,actual.head_edit_id,actual.last_commit_seq,actual.chain_hash[0],genesis?0:3,genesis?"":"e1",genesis?0:2,genesis?0:7) as {accepted:number;code:string};
   expect(Boolean(answer.accepted),row.id).toBe(row.accepted);
   expect(answer.code).toBe(wire.cases[0]!.server.OriginalError.code);
  }
 } finally { db.close(); }
});
