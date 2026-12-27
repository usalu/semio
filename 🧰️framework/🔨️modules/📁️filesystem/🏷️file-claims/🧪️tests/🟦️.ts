/** 🏷️ Contract: declared file claims fold from events (language-agnostic scenarios, checked against an independent Python oracle), the first claimer wins, a claim is stale after its time to live, the events live as one atomic file each, and every agent gets its own output folder below the generated folder of its ticket.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{storeGateV1}from"../../🔌️store-gate/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};
import{FILE_CLAIMS_POLICY_V1 as policy,agentOutputDirV1,appendClaimEventV1,checkClaimV1,claimDirectoriesV1,claimFilesV1,claimInputRefusalTextV1,claimVerdictTextV1,ensureAgentOutputDirV1,foldClaimEventsV1,listClaimsV1,normalizeClaimPathV1,pruneClaimEventsV1,readClaimEventsV1,releaseClaimsV1,validClaimAgentV1,type ClaimEventV1}from"../🟦️.ts";

const scratch=():string=>mkdtempSync(join(tmpdir(),"claims-"));
const NOW=1000000000000;

test("the fixture satisfies the closed schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
});

test("every scenario folds to the claims, conflicts and answers of the fixture",()=>{
 for(const row of fixture.scenarios){
  const state=foldClaimEventsV1(row.events as ClaimEventV1[],row.nowMs);
  expect(state.claims,row.name).toEqual(row.claims);
  expect(state.conflicts,row.name).toEqual(row.conflicts);
  for(const query of row.queries as readonly{agent:string;path:string;granted:boolean;reason:"granted"|"refreshed"|"held";holder?:string;heldPath?:string}[]){
   const verdict=checkClaimV1(state,query.agent,query.path);
   expect({granted:verdict.granted,reason:verdict.reason,holder:verdict.holder,heldPath:verdict.heldPath},`${row.name}: ${query.agent} ${query.path}`).toEqual({granted:query.granted,reason:query.reason,holder:query.holder,heldPath:query.heldPath});
  }
 }
});

test("every path, agent name and output folder vector holds",()=>{
 for(const row of fixture.paths)expect(normalizeClaimPathV1(row.input),JSON.stringify(row.input)).toBe(row.path??undefined);
 for(const row of fixture.agents)expect(validClaimAgentV1(row.agent),JSON.stringify(row.agent)).toBe(row.valid);
 for(const row of fixture.outputs)expect(agentOutputDirV1(row.ticket,row.agent),row.agent).toBe(row.path??undefined);
});

test("the independent Python oracle reaches the same folds",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stderr).toBe("");expect(run.stdout).toContain(" 0 mismatches");expect(run.status).toBe(0);
});

test("the events are one file each, two agents see each other, a refused claim writes nothing, a release frees the path",()=>{
 const root=scratch(),dirs=claimDirectoriesV1({root,environment:{}});
 let clock=NOW,counter=0;
 const world={now:()=>clock++,id:()=>(++counter).toString(16).padStart(8,"0")};
 try{
  expect(claimFilesV1(dirs,{agent:"a",paths:["./src/x.ts","docs/"],ticket:"26/11/29/X",note:"first"},world).map(row=>[row.reason,row.granted])).toEqual([["granted",true],["granted",true]]);
  const second=claimFilesV1(dirs,{agent:"b",paths:["src/x.ts","docs/a.md","other.ts"]},world);
  expect(second.map(row=>[row.reason,row.holder,row.heldPath])).toEqual([["held","a","src/x.ts"],["held","a","docs/"],["granted",undefined,undefined]]);
  expect(readdirSync(dirs.write).length).toBe(3);
  expect(claimFilesV1(dirs,{agent:"a",paths:["src/x.ts"]},world)[0]!.reason).toBe("refreshed");
  expect(releaseClaimsV1(dirs,{agent:"b",paths:["src/x.ts","other.ts"],kind:"fixed"},world)).toEqual(["other.ts"]);
  expect(releaseClaimsV1(dirs,{agent:"a",paths:["src/x.ts"]},world)).toEqual(["src/x.ts"]);
  expect(listClaimsV1(dirs,clock).claims.map(row=>`${row.agent}:${row.path}`)).toEqual(["a:docs/"]);
  expect(claimFilesV1(dirs,{agent:"b",paths:["src/x.ts"]},world)[0]!.granted).toBe(true);
  const text=claimVerdictTextV1(second[0]!,{nowMs:NOW+5*60000,sinceMs:NOW,ticket:"26/11/29/X",note:"first"});
  expect(text).toContain("src/x.ts");expect(text).toContain("5 min");expect(text).toContain("Min.");expect(text).toContain("Ticket 26/11/29/X");expect(text).toContain(" / ");
  expect(()=>claimFilesV1(dirs,{agent:"a",paths:["../x"]},world)).toThrow("Pfad");
  expect(()=>claimFilesV1(dirs,{agent:"a b",paths:["x"]},world)).toThrow("Agentenname");
  expect(claimInputRefusalTextV1("invalid-agent","a b")).toContain(" / ");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("two agents that claim the same path in the same instant end with exactly one winner, the earlier event, and the other sees the holder",()=>{
 const root=scratch(),dirs=claimDirectoriesV1({root,environment:{}});
 try{
  const answer=claimFilesV1(dirs,{agent:"late",paths:["f.ts"]},{now:()=>NOW,id:()=>{appendClaimEventV1(dirs.write,{version:1,id:"00000001",kind:"claimed",agent:"early",path:"f.ts",atMs:NOW});return"00000002";}});
  expect(answer[0]).toMatchObject({granted:false,holder:"early"});
  expect(listClaimsV1(dirs,NOW).claims.map(row=>row.agent)).toEqual(["early"]);
  expect(readdirSync(dirs.write).length).toBe(2);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a claim of many paths reads every folder once before and once after, never opens an expired event and removes the own ones",()=>{
 const root=scratch(),write=join(root,"own"),other=join(root,"other");
 try{
  const event=(directory:string,index:number,agent:string,path:string,atMs:number):void=>{appendClaimEventV1(directory,{version:1,id:index.toString(16).padStart(8,"0"),kind:"claimed",agent,path,atMs});};
  for(let index=0;index<40;index++){event(write,index,"old","old/"+index,NOW-policy.retentionMilliseconds-index);event(other,index,"old","old/"+index,NOW-policy.retentionMilliseconds-index-1);}
  event(other,99,"peer","a/7",NOW-1000);
  let reads=0;
  const folders=[write,other],read=new Proxy(folders,{get(target,key,receiver){if(key===Symbol.iterator)reads++;return Reflect.get(target,key,receiver);}});
  const paths=Array.from({length:50},(_,index)=>"a/"+index),verdicts=claimFilesV1({write,read},{agent:"me",paths:[...paths,"a/0"]},{now:()=>NOW});
  expect(reads).toBe(2);
  expect(verdicts.filter(verdict=>!verdict.granted).map(verdict=>[verdict.path,verdict.holder])).toEqual([["a/7","peer"]]);
  expect(verdicts.map(verdict=>verdict.path)).toEqual([...paths,"a/0"]);
  expect(verdicts.at(-1)!.reason).toBe("refreshed");
  expect(readdirSync(write).length).toBe(50);
  expect(readdirSync(other).length).toBe(41);
  expect(readClaimEventsV1([other],NOW-policy.retentionMilliseconds).events.length).toBe(1);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("damaged, oversize and foreign files are skipped and counted, old events are pruned, the fleet store gives each origin its own folder and everybody reads all",async()=>{
 const root=scratch(),store=join(root,"store"),dirs=claimDirectoriesV1({root,environment:{}});
 try{
  appendClaimEventV1(dirs.write,{version:1,id:"0000000a",kind:"claimed",agent:"a",path:"f.ts",atMs:NOW});
  writeFileSync(join(dirs.write,"0000000000001-x-ffffffff.json"),"{damaged");
  writeFileSync(join(dirs.write,"0000000000002-x-fffffffe.json"),JSON.stringify({version:1,id:"fffffffe",kind:"claimed",agent:"../x",path:"f",atMs:2}));
  writeFileSync(join(dirs.write,"0000000000003-x-fffffffd.json"),JSON.stringify({version:1,id:"fffffffd",kind:"claimed",agent:"x",path:"f",atMs:3,pad:"x".repeat(policy.maximumEventBytes)}));
  writeFileSync(join(dirs.write,"readme.txt"),"x");
  const read=readClaimEventsV1(dirs.read);
  expect([read.events.length,read.damaged]).toEqual([1,3]);
  expect(pruneClaimEventsV1(dirs.write,NOW+policy.retentionMilliseconds)).toBe(4);
  expect(readdirSync(dirs.write)).toEqual(["readme.txt"]);
  mkdirSync(join(store,"v1","origins","m1"),{recursive:true});mkdirSync(join(store,"v1","origins","m2"),{recursive:true});
  expect(claimDirectoriesV1({root,environment:{SEMIO_FLEET_STORE_ROOT:store},origin:"m1"}).skipped?.access).toBe("unknown");
  await storeGateV1.settle(store);
  const one=claimDirectoriesV1({root,environment:{SEMIO_FLEET_STORE_ROOT:store},origin:"m1"}),two=claimDirectoriesV1({root,environment:{SEMIO_FLEET_STORE_ROOT:store},origin:"m2"});
  expect(one.write).toBe(join(store,"v1","origins","m1","claims"));expect(one.read).toEqual([join(store,"v1","origins","m1","claims"),join(store,"v1","origins","m2","claims")]);
  claimFilesV1(one,{agent:"on-m1",paths:["shared.ts"]},{now:()=>NOW});
  expect(claimFilesV1(two,{agent:"on-m2",paths:["shared.ts"]},{now:()=>NOW+1})[0]).toMatchObject({granted:false,holder:"on-m1"});
  expect(existsSync(join(store,"v1","origins","m2","claims"))).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an agent output folder lies below the generated folder of its ticket and is created on demand",()=>{
 const root=scratch(),ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/SLUG";
 try{
  const made=ensureAgentOutputDirV1(root,ticket,"H273")!;
  expect(made).toBe(join(root,...ticket.split("/"),"🗑️generated","H273"));expect(existsSync(made)).toBe(true);
  expect(ensureAgentOutputDirV1(root,ticket,"../x")).toBeUndefined();
  expect(agentOutputDirV1(`${ticket}/`,"a")).toBe(`${ticket}/🗑️generated/a`);
 }finally{rmSync(root,{recursive:true,force:true});}
});
