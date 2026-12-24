/** 🧵️ Rows torn by a second writer come back, and compaction loses no line that is appended while it runs.
 * @see ../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {appendFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendConflictEventsV1,compactConflictEventsV1,openConflictsV1,repairTornRowsV1,type ConflictEventV1} from "../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const row=(event:ConflictEventV1["event"],path:string,reason:ConflictEventV1["reason"],hlc="1-000000-x"):ConflictEventV1=>({event,path,hlc,sha256:"0".repeat(64),base:null,local:null,reason,held:true,atMs:1});
const fresh=():{root:string;log:string}=>{const root=mkdtempSync(join(tmpdir(),"group-torn-"));scratch.push(root);mkdirSync(join(root,".cache","f","conflicts"),{recursive:true});return {root,log:join(root,".cache","f","conflicts","events.jsonl")};};

test("a row split at any byte by a foreign block is restored once",()=>{
 const daemon=JSON.stringify(row("conflict-resolved","d.ts","diverged"));
 for(let cut=1;cut<daemon.length;cut++){
  const {root,log}=fresh();
  writeFileSync(log,`${JSON.stringify(row("conflict-detected","d.ts","diverged"))}\n`);
  appendFileSync(log,daemon.slice(0,cut));
  appendConflictEventsV1(root,[row("conflict-detected","g.ts","change-group","group-1")]);
  appendFileSync(log,`${daemon.slice(cut)}\n`);
  repairTornRowsV1(root);
  expect([cut,openConflictsV1(root).has("d.ts"),openConflictsV1(root).has("g.ts")]).toEqual([cut,false,true]);
  expect(repairTornRowsV1(root)).toBe(0);
 }
});

test("compaction keeps foreign lines and the rows that still hold",()=>{
 const {root,log}=fresh();
 appendConflictEventsV1(root,[row("conflict-detected","s.ts","set"),row("conflict-detected","a.ts","change-group","group-1"),row("conflict-resolved","a.ts","change-group","group-1"),row("conflict-detected","b.ts","change-group","group-2")]);
 expect(compactConflictEventsV1(root,"change-group")).toBe(true);
 expect(readFileSync(log,"utf8").trim().split("\n").map(line=>(JSON.parse(line) as ConflictEventV1).path)).toEqual(["s.ts","b.ts"]);
});

test("nothing is rewritten while another writer is active or the log is small",()=>{
 const {root}=fresh();
 appendConflictEventsV1(root,[{...row("conflict-detected","s.ts","set"),atMs:5000},row("conflict-detected","a.ts","change-group","group-1"),row("conflict-resolved","a.ts","change-group","group-1")]);
 expect(compactConflictEventsV1(root,"change-group",{quietMilliseconds:10_000,minimumBytes:0,now:6000})).toBe(false);
 expect(compactConflictEventsV1(root,"change-group",{quietMilliseconds:10_000,minimumBytes:1_000_000,now:60_000})).toBe(false);
 expect(compactConflictEventsV1(root,"change-group",{quietMilliseconds:10_000,minimumBytes:0,now:60_000})).toBe(true);
});
