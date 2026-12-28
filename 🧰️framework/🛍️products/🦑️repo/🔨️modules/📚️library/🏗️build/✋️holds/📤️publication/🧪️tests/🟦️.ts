/** 🚧️ Contract: nothing is published into the fleet store while `native` or `self-reinstall` is held for this machine, by hand or in the background; only stand-in stores and stand-in binaries take part.
 * @see ../🟦️.ts, ../🧪️vectors.json the shared vectors, ../🐍️.py the oracle */
import{afterAll,expect,test}from"bun:test";
import{chmodSync,existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import reinstall from"../../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json"with{type:"json"};
import{publishNativeAfterInstallV1}from"../../../../../💻️client/🔌️mcp/📥️installation/🟦️.ts";
import{publishGreenRepoReleaseV1,requireGreenPublicationV1}from"../../../../../💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts";
import{fleetFetchContextV1}from"../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import{automaticInstallRefusedV1,publicationHoldForRootV1,publicationHoldV1,publicationRefusedV1}from"../🟦️.ts";
import{buildHoldFileOfV1}from"../../🟦️.ts";
import vectors from"../🧪️vectors.json"with{type:"json"};
import{writeReleasedHoldsV1}from"./🧫️released.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const listing=(directory:string):string[]=>existsSync(directory)?readdirSync(directory,{withFileTypes:true,recursive:true}).map(row=>join(row.parentPath,row.name).slice(directory.length)+(row.isFile()?":"+statSync(join(row.parentPath,row.name)).size:"")).sort():[];
function machine(origin:string|null,released:readonly string[]|string|null){
 const base=mkdtempSync(join(tmpdir(),"publication-hold-"));roots.push(base);
 const root=join(base,"worktree"),store=join(base,"store"),binary=join(base,"repo");
 mkdirSync(join(root,".cache","f"),{recursive:true});mkdirSync(join(store,"v1"),{recursive:true});
 writeFileSync(binary,`#!/bin/sh\necho '{"version":1,"ok":true,"digest":"${"a".repeat(64)}","modules":0,"schemas":0,"texts":0,"error":null}'\n`);chmodSync(binary,0o755);
 if(origin!==null)writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:origin,groupId:"g1",storeRoot:store,key:"k"}));
 writeReleasedHoldsV1(root,released);
 return{base,root,store,binary};
}
const environmentOf=(root:string,background:boolean,language?:string):Record<string,string>=>({SEMIO_WORKSPACE_ROOT:root,SEMIO_FLEET_ENTRY_DIR:join(root,"entry"),...language?{SEMIO_LANGUAGE:language}:{},...background?{[reinstall.installSource]:reinstall.installSourceHeal,[reinstall.attempted]:String(reinstall.maximumHandoffs)}:{}});

test("the oracle agrees with the vectors",()=>{
 const run=Bun.spawnSync(["python3","-I",join(import.meta.dir,"..","🐍️.py")]);
 expect(run.exitCode,run.stderr.toString()).toBe(0);
});
for(const row of vectors.verdicts)test(`verdict: ${row.name}`,()=>{
 const verdict=publicationHoldV1({machine:row.machine as never,store:row.store,file:buildHoldFileOfV1(row.file??undefined)});
 expect([verdict.held,verdict.rows.map(item=>item.code)]).toEqual([row.held,row.codes]);
});
for(const row of vectors.runs)test(`daemon binary: ${row.name}`,async()=>{
 const{root,store,binary}=machine(row.origin,row.released),before=listing(store),lines:string[]=[];
 expect(await publishNativeAfterInstallV1(binary,"b".repeat(64),root,environmentOf(root,row.background),line=>lines.push(line)),lines.join("\n")).toBe(row.publishes);
 if(row.publishes)expect(listing(join(store,"v1","native")).length).toBeGreaterThan(0);
 else expect(listing(store)).toEqual(before);
},60_000);
for(const row of vectors.runs.filter(item=>!item.background))test(`green release: ${row.name}`,async()=>{
 const{root,store,binary}=machine(row.origin,row.released),before=listing(store),lines:string[]=[],free=publicationHoldForRootV1(root,true).held===false;
 const result=await publishGreenRepoReleaseV1({binary,context:fleetFetchContextV1({},root,{storeRoot:store,remote:undefined}),generation:"d".repeat(64),environment:{SEMIO_LANGUAGE:"en"},say:line=>lines.push(line)});
 expect(result.outcome==="held",lines.join("\n")).toBe(!free);
 expect(listing(store)).toEqual(before);
},60_000);
test("the refusal is one line that names the holds and the hold file in English and German",()=>{
 const{root}=machine("g1-server",[]),lines:string[]=[];
 expect(publicationRefusedV1(root,true,line=>lines.push(line),{})).toBe(true);
 expect(lines).toHaveLength(1);
 for(const part of["native (held)","self-reinstall (held)","🔣️holds.json","refused","verweigert"," / "])expect(lines[0]).toContain(part);
});
test("a moved machine state frees nothing",()=>{
 const{root,base}=machine("g1-server",[]),previous=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 process.env.SEMIO_MACHINE_STATE_DIRECTORY=join(base,"elsewhere");
 try{expect(publicationHoldForRootV1(root,true).held).toBe(true);}finally{if(previous===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previous;}
});
test("an automatic install is refused before it builds, an install by hand runs",()=>{
 const held=machine("g1-server",[]),free=machine("g1-server",["g1-server"]),said:string[]=[],say=(line:string)=>said.push(line);
 expect(automaticInstallRefusedV1(held.root,true,say,environmentOf(held.root,true,"en"))).toBe(true);
 expect(automaticInstallRefusedV1(held.root,true,say,{[reinstall.installSource]:reinstall.installSourceHeal})).toBe(true);
 expect(automaticInstallRefusedV1(held.root,true,say,environmentOf(held.root,false,"en"))).toBe(false);
 expect(automaticInstallRefusedV1(free.root,true,say,environmentOf(free.root,true,"en"))).toBe(false);
 expect(said).toHaveLength(2);expect(listing(held.store)).toEqual(["/v1"]);
});
test("an install of a held server goes on: the required green publication ends in held, not in a failure",async()=>{
 const{root,store,binary}=machine("g1-server",[]),before=listing(store),lines:string[]=[];
 await requireGreenPublicationV1({binary,context:fleetFetchContextV1({},root,{storeRoot:store,remote:undefined}),generation:"d".repeat(64),environment:{SEMIO_LANGUAGE:"en"},say:line=>lines.push(line)});
 expect(lines).toHaveLength(1);expect(lines[0]).toContain("Native publication refused");
 expect(listing(store)).toEqual(before);
});
