/** 🧪️ A later round of a landing repeats only the gates whose inputs a live change touched. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import vectors from "./🔣️.json";
import journalPolicy from "../../../📜️change-journal/🔣️.json";
import {journalReadV1} from "../../../📜️change-journal/🟦️.ts";
import {rustGraphOfIndexV1} from "../../../🦀️rust-change/🟦️.ts";
import {landChangedLiveV1,landInputMatchesV1,landRecheckScopeV1,landRustInputsV1,landSettleSnapshotV1,landSnapshotV1,landTestDataV1} from "../🟦️.ts";

const write=(root:string,file:string,text:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);};
const graph=rustGraphOfIndexV1({byDirectory:new Map(Object.entries(vectors.graph.crates)),dependencies:new Map(Object.entries(vectors.graph.needs))});
const inputs:Record<string,readonly string[]>={...Object.fromEntries(Object.entries(vectors.gates).map(([key,file])=>[key,[file,...landTestDataV1(file)]])),rust:await landRustInputsV1(graph,vectors.graph.touched)};
const changeset={stage:{version:1,id:"s",lane:"L",title:"",bases:{},deletes:[]},entries:[],bytes:new Map()} as never;

test("the matcher and the scopes agree with the independent reading",async()=>{
 const python=Bun.spawn([process.platform==="win32"?"python":"python3",join(import.meta.dir,"🐍️.py")],{stdin:new Blob([JSON.stringify(inputs)]),stdout:"pipe"});
 const other=await new Response(python.stdout).json() as {covers:boolean[];stale:string[][]};
 expect(vectors.matches.map(row=>landInputMatchesV1(row.input,row.path))).toEqual(vectors.matches.map(row=>row.covers));
 expect(other.covers).toEqual(vectors.matches.map(row=>row.covers));
 const stale=vectors.changes.map(change=>[...landRecheckScopeV1({inputs,rows:[]},change.paths).stale].filter((key,_,all)=>key!=="bench"||all.length>1).sort());
 expect(stale).toEqual(vectors.changes.map(change=>change.stale));
 expect(other.stale).toEqual(vectors.changes.map(change=>change.stale));
});

test("what cannot be listed repeats on any change, and a switched off narrow mode repeats every gate",()=>{
 const rule={narrow:true,shadowLandings:10,ignored:["notes/**"]},unlisted={...inputs,"test:u/🧪️tests/🟦️.ts":["u/🧪️tests/🟦️.ts","**"]};
 expect([...landRecheckScopeV1({inputs:unlisted,rows:[]},["docs/readme.md"],rule).stale].sort()).toEqual(["bench","test:u/🧪️tests/🟦️.ts","tests"]);
 expect([...landRecheckScopeV1({inputs:unlisted,rows:[]},["notes/x.md"],rule).stale]).toEqual(["bench"]);
 expect([...landRecheckScopeV1({inputs,rows:[]},["docs/readme.md"],{...rule,narrow:false}).stale].filter(key=>key!=="tests").sort()).toEqual(["bench","rust",...Object.keys(vectors.gates)].sort());
});

test("the change journal tells a new file that no digest could, and nothing outside the inputs",async()=>{
 const root=mkdtempSync(join(tmpdir(),"recheck-"));
 try{
  const store=join(root,"store"),segment=join(store,...journalPolicy.store.directory,"peer",journalPolicy.journal.segmentsDirectory,"000000000001"+journalPolicy.journal.extension);
  const line=(path:string)=>JSON.stringify({hlc:"1-0-peer",path,operation:"put"})+"\n";
  write(root,"store/.keep","");mkdirSync(dirname(segment),{recursive:true});writeFileSync(segment,line("old.ts"));
  await landSettleSnapshotV1({journal:{store,cursor:{}}});
  const snapshot=landSnapshotV1(root,changeset,inputs,[],{store,cursor:journalReadV1(store,undefined).cursor});
  writeFileSync(segment,line("old.ts")+line("docs/readme.md"));
  expect(landChangedLiveV1(root,snapshot)).toEqual([]);
  writeFileSync(segment,line("old.ts")+line("docs/readme.md")+line("m/🧪️tests/🧫️fixtures/new.json"));
  expect(landChangedLiveV1(root,snapshot)).toEqual(["m/🧪️tests/🧫️fixtures/new.json"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
