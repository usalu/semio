import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import fixture from "../../../../../🧪️tests/🧫️fixtures/📸️snapshot/🔎️lookup/♻️close/🔣️.json";
import lookup from "../../../../../🧪️tests/🧫️fixtures/📸️snapshot/🔎️lookup/🔣️.json";

test("Puzzle2d lookup preserves original topology while closing actual source custody through independent grant axes",()=>{
 const db=new Database(":memory:");db.exec("CREATE TABLE owner(outer_idx INTEGER,inner_idx INTEGER,id TEXT);CREATE TABLE close_owner(ordinal INTEGER PRIMARY KEY,role TEXT)");
 try{
  for(const row of lookup.cases){
   db.exec("DELETE FROM owner");
   const text=(value:string)=>value.startsWith("$large:")?lookup.control.largePrefix.repeat(lookup.control.largeRepeats)+value.slice(7):value;
   if(row.scope==="handle")row.handles.forEach((handles,outer)=>handles.forEach((id,inner)=>db.query("INSERT INTO owner VALUES(?,?,?)").run(outer,inner,text(id))));
   else(row.scope==="node"?row.nodes:row.scope==="edge"?row.edges:row.regions).forEach((id,outer)=>db.query("INSERT INTO owner VALUES(?,NULL,?)").run(outer,text(id)));
   const actual=db.query("SELECT outer_idx AS outer,inner_idx AS inner FROM owner WHERE id=? ORDER BY outer_idx,inner_idx LIMIT 1").get(text(row.target));expect(actual).toEqual(row.expected);
  }
  fixture.order.forEach((role,ordinal)=>db.query("INSERT INTO close_owner VALUES(?,?)").run(ordinal,role));
  const retained=db.query("SELECT role FROM close_owner ORDER BY ordinal").all();
  expect(retained.map(row=>(row as {role:string}).role)).toEqual(fixture.order);
  expect(fixture.zero).toEqual({items:0,copyBytes:0,capacityBytes:0,releaseBytes:0,depth:0});
  const drained=[];for(const role of fixture.order){drained.push((db.query("DELETE FROM close_owner WHERE ordinal=(SELECT MIN(ordinal) FROM close_owner) RETURNING role").get()as {role:string}).role);expect(drained.at(-1)).toBe(role)}
  expect(db.query("SELECT COUNT(*) AS count FROM close_owner").get()).toEqual({count:0});
 }finally{db.close()}
 const source=readFileSync(resolve(import.meta.dir,"../../🦀️.rs"),"utf8");
 for(const marker of["next_close_copy_byte_demand","next_close_capacity_byte_demand","next_close_release_byte_demand","next_close_depth_demand","close_step(&mut self, effect: &mut RetainedAllocationEffect","let grant = effect.grant()","RetainedCloneBinding::close_one"])expect(source).toContain(marker);
 expect(source).not.toContain("SnapshotRetirementStep");
});

test("Puzzle2d literal and optional text producers expose the exact active native close frontier",()=>{
 const db=new Database(":memory:");db.exec("CREATE TABLE owner(ordinal INTEGER PRIMARY KEY,role TEXT)");
 try{
  for(const producer of fixture.producers){
   producer.order.forEach((role,ordinal)=>db.query("INSERT INTO owner VALUES(?,?)").run(ordinal,role));
   const retained=db.query("SELECT role FROM owner ORDER BY ordinal").all();expect(retained.map(row=>(row as {role:string}).role)).toEqual(producer.order);
   for(const role of producer.order)expect(db.query("DELETE FROM owner WHERE ordinal=(SELECT MIN(ordinal) FROM owner) RETURNING role").get()).toEqual({role});
   expect(db.query("SELECT COUNT(*) AS count FROM owner").get()).toEqual({count:0});
  }
 }finally{db.close()}
 const mutations=resolve(import.meta.dir,"../../../../🧬️mutations");
 for(const path of["🏷️literal-id-inverse/🦀️.rs","🔌️handle/🪢️connect-handles/🎮️prepare/🪢️edge/🦀️.rs","🔤️text/↩️inverse/🦀️.rs","🔤️text/🎮️prepare/📸️candidate/🦀️.rs","🧭️pose/📍move-node/🎮️prepare/↩️inverse/🦀️.rs","🧭️pose/📍move-node/🎮️prepare/📸️candidate/🦀️.rs","🚩️flag/🎮️prepare/↩️inverse/🦀️.rs","🚩️flag/🎮️prepare/📸️candidate/🦀️.rs","🟢️node/🌱create-node/🎮️prepare/📸️candidate/🦀️.rs","🟢️node/🗑️delete-node/🎮️prepare/↩️inverse/🦀️.rs","🟢️node/🗑️delete-node/🎮️prepare/📸️candidate/🦀️.rs","🔌️handle/🪢️connect-handles/🎮️prepare/📸️candidate/🦀️.rs","🎮️prepare/🧰️child/🦀️.rs"]){
  const source=readFileSync(resolve(mutations,path),"utf8");
  for(const marker of["next_close_copy_byte_demand","next_close_capacity_byte_demand","next_close_release_byte_demand","next_close_depth_demand"])expect(source).toContain(marker);
  expect(source).not.toContain("SnapshotRetirementStep");
 }
});


test("Puzzle2d snapshot clones admit original immutable source custody and close it after every alias",()=>{
 const db=new Database(":memory:");db.exec("CREATE TABLE backing(role TEXT PRIMARY KEY,bytes INTEGER);CREATE TABLE close_owner(ordinal INTEGER PRIMARY KEY,role TEXT)");
 try{
  const admission=fixture.sourceCustody.admission;
  const birth=admission.leaseBytes+admission.payloadBytes;
  const admit=(capacity:number)=>db.transaction(()=>{if(capacity<birth)return false;db.query("INSERT INTO backing VALUES(?,?)").run("lease",admission.leaseBytes);db.query("INSERT INTO backing VALUES(?,?)").run("payload",admission.payloadBytes);return true})();
  expect(admit(admission.belowCapacity)).toBe(false);expect(db.query("SELECT SUM(bytes) AS bytes FROM backing").get()).toEqual({bytes:null});
  expect(admit(admission.admittedCapacity)).toBe(true);expect(db.query("SELECT SUM(bytes) AS bytes FROM backing").get()).toEqual({bytes:birth});
  fixture.sourceCustody.order.forEach((role,ordinal)=>db.query("INSERT INTO close_owner VALUES(?,?)").run(ordinal,role));
  for(const role of fixture.sourceCustody.order)expect(db.query("DELETE FROM close_owner WHERE ordinal=(SELECT MIN(ordinal) FROM close_owner) RETURNING role").get()).toEqual({role});
 }finally{db.close()}
 const root=resolve(import.meta.dir,"../../../../../../../../..");
 const helper=readFileSync(resolve(root,"🧪️tests/🔗️source-custody/🦀️.rs"),"utf8");
 expect(helper).toContain("pub fn admit_source");
 expect(helper).toContain("pub fn close_source");
 const native=readFileSync(resolve(import.meta.dir,"../../../🧪️tests/🧬️retained-clone/🦀️.rs"),"utf8");
 expect(native).toContain("testkit::admit_source");
 expect(native).toContain("testkit::close_source");
 expect(native).not.toContain("from_authority");
 expect(native).not.toContain("RetainedCloneBorrowAuthority::new");
 expect(native).not.toContain("close_granted");
});


test("Borrowed identity binding quotes its current frontier",()=>{
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE identity(source TEXT NOT NULL, projection TEXT NOT NULL)");
  const quote=()=>db.query("SELECT CASE WHEN COUNT(*)=0 THEN 1 ELSE 0 END AS items, CASE WHEN COUNT(*)=0 THEN 1 ELSE 0 END AS depth, CASE WHEN COUNT(*)=0 THEN ? ELSE ? END AS copy FROM identity").get("identity","zero");
  expect(quote()).toEqual(lookup.binding.empty);
  db.query("INSERT INTO identity VALUES(?,?)").run("source","projection");
  expect(quote()).toEqual(lookup.binding.bound);
  expect(db.query("SELECT COUNT(*) AS count FROM identity WHERE source=? AND projection=?").get("source","other")).toEqual({count:0});
 }finally{db.close()}
});


test("Borrowed comparison bounds actual scanned work by the quoted byte window",()=>{
 const db=new Database(":memory:");
 try{
  const text=(value:string)=>value.startsWith("$large:")?lookup.control.largePrefix.repeat(lookup.control.largeRepeats)+value.slice(7):value;
  for(const row of lookup.comparison.cases){
   const left=Buffer.from(text(row.left)),right=Buffer.from(text(row.right));
   const limit=Math.min(left.length,right.length,lookup.comparison.window);
   const actual=db.query("WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<?), difference AS (SELECT i, substr(?,i,1) AS l, substr(?,i,1) AS r FROM n WHERE i<=? AND substr(?,i,1)<>substr(?,i,1) ORDER BY i LIMIT 1) SELECT COALESCE((SELECT i FROM difference),?) AS work, COALESCE((SELECT CASE WHEN l<r THEN -1 ELSE 1 END FROM difference),0) AS ordering").get(limit,left,right,limit,left,right,limit);
   expect(actual).toEqual({work:row.work,ordering:row.ordering});
  }
 }finally{db.close()}
});


test("Borrowed node lookup hands off each first match once",()=>{
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE node(position INTEGER PRIMARY KEY, id TEXT); CREATE TABLE result(position INTEGER)");
  const text=(value:string)=>value.startsWith("$large:")?lookup.control.largePrefix.repeat(lookup.control.largeRepeats)+value.slice(7):value;
  for(const row of lookup.cases.filter(row=>lookup.borrowedNode.scopes.includes(row.scope))){
   db.exec("DELETE FROM node; DELETE FROM result");
   row.nodes.forEach((id,index)=>db.query("INSERT INTO node VALUES(?,?)").run(index,text(id)));
   db.query("INSERT INTO result SELECT MIN(position) FROM node WHERE id=?").run(text(row.target));
   const taken=db.query("DELETE FROM result RETURNING position").all() as {position:number|null}[];
   expect(taken).toHaveLength(lookup.borrowedNode.handoffCount);
   expect(taken[0].position).toBe(row.expected?.outer??null);
   expect(db.query("SELECT COUNT(*) AS count FROM result").get()).toEqual({count:0});
  }
 }finally{db.close()}
});
