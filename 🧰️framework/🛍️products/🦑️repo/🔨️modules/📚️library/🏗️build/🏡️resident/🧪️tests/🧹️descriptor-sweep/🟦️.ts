import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {liveDescriptorsV1,liveGenerationsV1,liveServicesV1,olderBusyServiceV1} from "../../🏛️service/🌐️host/🟨️.mjs";

/** 🧹️ Contract: the one sweep where service descriptors are listed removes the descriptor of a process that is gone (or whose pid a newer process reuses) and keeps every live one, whichever reader or starter lists them; an unreadable descriptor and a file that is no descriptor stay untouched.
 * @see ../../🏛️service/🌐️host/🟨️.mjs `liveDescriptorsV1` */
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const identity={root:"/w",state:""};
const descriptor=(pid:number,extra:object={})=>JSON.stringify({v:1,pid,startMs:1000+pid,startedAt:pid,implementation:"i"+pid,identity,busy:0,endpoint:"/e",...extra});
const store=()=>{
 const directory=mkdtempSync(join(tmpdir(),"sweep-"));roots.push(directory);mkdirSync(directory,{recursive:true});
 writeFileSync(join(directory,"host-aaaaaaaaaaaa.json"),descriptor(11));
 writeFileSync(join(directory,"host-bbbbbbbbbbbb.json"),descriptor(22));
 writeFileSync(join(directory,"host-cccccccccccc.json"),descriptor(33));
 writeFileSync(join(directory,"host-dddddddddddd.json"),"{torn");
 writeFileSync(join(directory,"notes.json"),descriptor(44));
 return directory;
};
const alive=(pid:number,startMs?:number)=>pid===11&&startMs===1011||pid===33&&startMs===9999;

test("every lister removes the dead descriptors it passes and keeps live, unreadable and foreign files",()=>{
 for(const lister of [
  (directory:string)=>liveServicesV1({directory,root:"/w",alive}),
  (directory:string)=>liveGenerationsV1({directory,identity,alive}),
  (directory:string)=>olderBusyServiceV1({directory,tag:"zzzzzzzzzzzz",since:Infinity,identity,alive}),
  (directory:string)=>liveDescriptorsV1({directory,alive}),
 ]){
  const directory=store();lister(directory);
  expect(readdirSync(directory).sort()).toEqual(["host-aaaaaaaaaaaa.json","host-dddddddddddd.json","notes.json"]);
 }
});

test("the answers stay what they were: the live services and generations are listed newest first",()=>{
 const directory=store();
 expect(liveServicesV1({directory,root:"/w",alive}).map(row=>row.pid)).toEqual([11]);
 expect(liveGenerationsV1({directory,identity,alive}).map(row=>row.pid)).toEqual([11]);
});

test("the descriptor the caller names to keep survives a dead process, and a listing that fails answers nothing",()=>{
 const directory=store();
 expect(liveDescriptorsV1({directory,alive,keep:"host-bbbbbbbbbbbb.json"}).map(row=>row.name)).toEqual(["host-aaaaaaaaaaaa.json"]);
 expect(existsSync(join(directory,"host-bbbbbbbbbbbb.json"))).toBe(true);
 expect(liveDescriptorsV1({directory:join(directory,"missing"),alive})).toEqual([]);
});
