/** 🪤️ Contract: the verdict of the mass-deletion guard is the same as the one of the independent Python oracle and of the expectations in the language-agnostic fixture; the held record is accepted and refused alike by our validator, by ajv against the schema and by the oracle; the guard holds a burst, lets small deletions flow, keeps what it holds across a reopen, and hands it back by prefix.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {DELETION_GUARD_POLICY_V1 as policy,EMPTY_HELD_RECORD_V1,belowPrefixV1,countByRootV1,createDeletionWindowV1,deletionExemptV1,deletionRootV1,heldStatusV1,judgeDeletionBurstV1,openDeletionGuardV1,readHeldRecordV1,readHeldRequestV1,clearHeldRequestV1,requestHeldV1,validHeldRecordV1,validHeldRequestV1} from "../🟦️.ts";

const scratch:string[]=[],python=testPythonV1(),oracle=join(import.meta.dirname,"🐍️.py"),fixtures=join(import.meta.dirname,"🧫️fixtures","🔣️.json");
const temp=():string=>{const path=mkdtempSync(join(tmpdir(),"deletion-guard-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const ajv=new Ajv({strict:true}),ajvRecord=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Record"}),ajvRequest=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Request"});
const map=(row:Readonly<Record<string,number|undefined>>):Map<string,number>=>new Map(Object.entries(row).filter((entry):entry is [string,number]=>entry[1]!==undefined));
const lines=python===null?null:Bun.spawnSync([python,oracle,fixtures]).stdout.toString().trim().split("\n");
const expected=(prefix:string):string[]=>(lines??[]).filter(line=>line.startsWith(`${prefix}:`));

test("the verdict of every vector is the expectation of the fixture and the line of the Python oracle",()=>{
 const oracleLines=expected("judge");
 if(lines!==null)expect(oracleLines.length).toBe(fixture.judge.length);
 fixture.judge.forEach((vector,index)=>{
  const verdict=judgeDeletionBurstV1({fresh:map(vector.fresh),window:map(vector.window),windowPublished:map(vector.windowPublished),held:map(vector.held),live:()=>map(vector.live)});
  expect([vector.id,verdict.held,[...verdict.reasons],[...verdict.roots]]).toEqual([vector.id,vector.expect.held,vector.expect.reasons,vector.expect.roots]);
  if(lines!==null)expect(oracleLines[index]).toBe(`judge:${vector.id}:${verdict.held}:${verdict.reasons.join(",")}:${verdict.roots.join(",")}`);
 });
});

test("the live files are read only when a rule can fire",()=>{
 let reads=0;
 const read=()=>{reads++;return map({a:100});};
 expect(judgeDeletionBurstV1({fresh:map({a:3}),window:map({}),windowPublished:map({}),held:map({}),live:read}).held).toBe(false);
 expect(reads).toBe(0);
 expect(judgeDeletionBurstV1({fresh:map({a:60}),window:map({}),windowPublished:map({}),held:map({}),live:read}).held).toBe(true);
 expect(reads).toBe(1);
});

test("roots, exemptions and prefixes agree with the oracle",()=>{
 const exempt=expected("exempt"),below=expected("below");
 fixture.exempt.forEach((vector,index)=>{
  expect([deletionExemptV1(vector.path),deletionRootV1(vector.path)]).toEqual([vector.exempt,vector.root]);
  if(lines!==null)expect(exempt[index]).toBe(`exempt:${vector.path}:${vector.exempt}:${vector.root}`);
 });
 fixture.below.forEach((vector,index)=>{
  expect(belowPrefixV1(vector.path,vector.prefix)).toBe(vector.below);
  if(lines!==null)expect(below[index]).toBe(`below:${vector.path}|${vector.prefix}:${vector.below}`);
 });
 expect([...countByRootV1(["a/1","a/2","b","c/x"])]).toEqual([["a",2],["b",1],["c",1]]);
});

test("the held record is accepted and refused alike by our validator, by ajv against the schema and by the Python oracle",()=>{
 const recordLines=[...expected("valid"),...expected("invalid")];
 if(lines!==null)expect(recordLines.length).toBe(fixture.valid.length+fixture.invalid.length);
 let index=0;
 for(const kind of ["valid","invalid"] as const)for(const vector of fixture[kind]){
  const accepted=kind==="valid";
  expect([kind,vector.id,validHeldRecordV1(vector.value),ajvRecord(vector.value)]).toEqual([kind,vector.id,accepted,accepted]);
  if(lines!==null)expect(recordLines[index]).toBe(`${kind}:${vector.id}:${accepted}`);
  index++;
 }
 expect(validHeldRecordV1(EMPTY_HELD_RECORD_V1)).toBe(true);
});

test("the request is closed and carries release or restore",()=>{
 for(const [value,accepted] of [[{version:1,action:"release",prefix:"",wallMs:0},true],[{version:1,action:"restore",prefix:"a/b",wallMs:5},true],[{version:1,action:"delete",prefix:"",wallMs:0},false],[{version:1,action:"release",prefix:"",wallMs:-1},false],[{version:1,action:"release",wallMs:0},false],[{version:1,action:"release",prefix:"",wallMs:0,extra:1},false]] as const)
  expect([validHeldRequestV1(value),ajvRequest(value)]).toEqual([accepted,accepted]);
});

test("the window forgets deletions after its length and splits published from held",()=>{
 const window=createDeletionWindowV1();
 window.note(0,map({a:5}),true);window.note(10,map({a:7,b:1}),false);
 expect([...window.view(20).all]).toEqual([["a",12],["b",1]]);
 expect([...window.view(20).published]).toEqual([["a",5]]);
 expect([...window.view(policy.windowMilliseconds+5).all]).toEqual([["a",7],["b",1]]);
 expect([...window.view(policy.windowMilliseconds+10).all]).toEqual([]);
});

test("a mass deletion is held, a small one flows, the record survives a reopen and goes back by prefix",async()=>{
 const worktree=temp(),live=()=>map({a:200,b:800}),paths=(root:string,count:number):string[]=>Array.from({length:count},(_,index)=>`${root}/f${index}`);
 let guard=await openDeletionGuardV1(worktree);
 const small=guard.decide("outgoing",paths("b",3),1000,live);
 expect([small.held,small.pass.length]).toEqual([false,3]);
 const burst=guard.decide("outgoing",[...paths("a",200),".git/objects/pack/x.pack"],2000,live);
 expect([burst.held,[...burst.reasons],[...burst.roots],burst.pass]).toEqual([true,["share","root"],["a"],[".git/objects/pack/x.pack"]]);
 await guard.flush();
 expect(validHeldRecordV1(JSON.parse(await Bun.file(join(worktree,".cache","f","held-deletions.json")).text()))).toBe(true);
 guard=await openDeletionGuardV1(worktree);
 expect(guard.record().outgoing.paths.length).toBe(200);
 expect(guard.record().outgoing.sinceMs).toBe(2000);
 const again=guard.decide("outgoing",paths("a",200),3000,live);
 expect([again.pass.length,guard.record().outgoing.paths.length]).toEqual([0,200]);
 const status=heldStatusV1(guard.record());
 expect([status.outgoing.count,status.outgoing.roots,status.outgoing.sample.length,status.incoming.count]).toEqual([200,["a"],5,0]);
 expect(guard.take("outgoing","a/f1")).toEqual(["a/f1"]);
 expect(guard.record().outgoing.paths.length).toBe(199);
 guard.reconcile("outgoing",new Set(["a/f2"]));
 expect(guard.record().outgoing.paths).toEqual(["a/f2"]);
 expect(guard.take("outgoing","")).toEqual(["a/f2"]);
 await guard.flush();
 expect(await readHeldRecordV1(worktree)).toEqual(EMPTY_HELD_RECORD_V1);
});

test("a path counted once is not counted again while it retries, and an allowed path always passes",async()=>{
 const guard=await openDeletionGuardV1(temp()),live=()=>map({a:100000}),many=Array.from({length:1500},(_,index)=>`a/f${index}`);
 for(let turn=0;turn<5;turn++)expect(guard.decide("incoming",many,turn*1000,live).held).toBe(false);
 const more=Array.from({length:600},(_,index)=>`a/g${index}`);
 expect(guard.decide("incoming",more,10_000,live).held).toBe(true);
 guard.allow(more,20_000);
 expect(guard.decide("incoming",more,11_000,live).pass.length).toBe(600);
});

test("the request goes through a file and is consumed",async()=>{
 const worktree=temp();
 expect(await readHeldRequestV1(worktree)).toBeUndefined();
 await requestHeldV1(worktree,"restore","a",42);
 expect(await readHeldRequestV1(worktree)).toEqual({version:1,action:"restore",prefix:"a",wallMs:42});
 await clearHeldRequestV1(worktree);
 expect(await readHeldRequestV1(worktree)).toBeUndefined();
});
