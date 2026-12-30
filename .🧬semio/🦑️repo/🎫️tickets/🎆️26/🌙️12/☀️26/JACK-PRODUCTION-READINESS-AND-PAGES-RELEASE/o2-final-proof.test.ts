import assert from "node:assert/strict";
import {test} from "bun:test";
import {Database} from "bun:sqlite";
import {join} from "node:path";
import {readJackPublicationRowsV1} from "./o1-final-proof";
import {readJackNativePublicationRowsV1,readJackPublicationRowsV2,readJackPublicationTransitionV1} from "./o2-final-proof";

test("the reconciled publication changes the pinned worker and three Rust test files",async()=>{
 const generated=join(import.meta.dirname,"🗑️generated");
 const [previous,current]=await Promise.all([readJackPublicationRowsV1(generated),readJackPublicationRowsV2(generated)]);
 for(const key of ["deletes","peers"] as const)assert.deepEqual(current[key],previous[key]);
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE a (path TEXT PRIMARY KEY, sha TEXT)");
  db.run("CREATE TABLE b (path TEXT PRIMARY KEY, sha TEXT)");
  for(const [table,rows] of [["a",previous.transport],["b",current.transport]] as const)
   for(const {path,sha} of rows)db.run("INSERT INTO "+table+" VALUES (?,?)",[path,sha]);
  const delta=db.query("SELECT a.path,a.sha AS before,b.sha AS after FROM a JOIN b USING(path) WHERE a.sha != b.sha").all() as {path:string;before:string;after:string}[];
  assert.equal(delta.length,1);
  assert.match(delta[0]!.path,/actor-loading-and-replies/u);
  assert.equal(delta[0]!.before,"b53c656d7031f9f7133749a5c64a55287837439666b6416794441e080ff3344d");
  assert.equal(delta[0]!.after,"abc3456ca0d1e8729438aba6a7c964ff180f87d69eb31e5331e16c18a8449150");
  assert.equal(current.transport.length,previous.transport.length);
  assert.deepEqual(current.r.map(row=>row.path).sort(),previous.r.map(row=>row.path).sort());
  db.run("DELETE FROM a");
  db.run("DELETE FROM b");
  for(const [table,rows] of [["a",previous.files],["b",current.files]] as const)
   for(const {path,sha} of rows)db.run("INSERT INTO "+table+" VALUES (?,?)",[path,sha]);
  const fixtureDelta=db.query("SELECT a.path,a.sha AS before,b.sha AS after FROM a JOIN b USING(path) WHERE a.sha != b.sha ORDER BY a.path").all() as {path:string;before:string;after:string}[];
  assert.deepEqual(fixtureDelta.map(row=>row.after).sort(),[
   "7b0fb48ffebf56b98414493366f0f6dd5ada1da8449043fa0e794c131a234eda",
   "c3bd2b0adf07ac9c57a765f4e91f64bef4a608c1efc38c56ddc21a944a1c2988",
   "cbe4e1e308508d6fa8ece210be2a91067c52008cfc28a463f0cae906430c1ddf",
  ]);
  const native=await readJackNativePublicationRowsV1(generated),transition=await readJackPublicationTransitionV1(generated);
  for(const row of fixtureDelta){
   assert.equal(native.files.find(file=>file.path===row.path)?.sha,row.after);
   assert(!transition.some(file=>file.path===row.path));
  }
 }finally{db.close()}
});
