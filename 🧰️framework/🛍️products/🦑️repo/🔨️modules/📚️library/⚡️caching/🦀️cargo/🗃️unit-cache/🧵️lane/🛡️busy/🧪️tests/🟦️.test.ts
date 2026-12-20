/** 🛡️ Contract: no lane is removed while a compiler holds a lock below it or a live process works in it or holds a file of it, and an idle lane stays removable.
 * @see ./🔣️.json
 * @see ../🟦️.ts */
import {afterEach,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {spawn} from "node:child_process";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {claimLaneCollectionV1,removeLaneV1} from "../../🟦️.ts";
import {laneBusyReasonV1,laneHeldByBuildV1,laneProcessFilesV1} from "../🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../🔏️key/🟦️.ts";
import fixture from "./🔣️.json";

const roots:string[]=[];
afterEach(()=>{for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});});
const lane=(locks:readonly string[]):string=>{const base=mkdtempSync(join(tmpdir(),"lane-busy-"));roots.push(base);for(const path of locks){mkdirSync(join(base,path,".."),{recursive:true});writeFileSync(join(base,path),"");}return base;};

test("the reason of a lane that is held follows the authored fixture",()=>{
 using db=new Database(":memory:");const oracle=db.query("select case when ?1 then 'compiler' when ?2 then 'cwd' when ?3 then 'open' else null end as reason");
 for(const row of fixture.reasons){expect(laneBusyReasonV1(row.evidence)??null,row.name).toBe(row.expect);expect((oracle.get(Number(row.evidence.compilerLock),Number(row.evidence.cwdInside),Number(row.evidence.openInside)) as {reason:string|null}).reason,row.name).toBe(row.expect);}
});

test("the probe of a lane answers the authored fixture with the lock and the census of its ports",()=>{
 for(const row of fixture.probes){
  const base=lane(Object.keys(row.locks));
  const lock=(path:string)=>{const state=(row.locks as Record<string,string>)[path.slice(base.length+1)];return state==="held"||state==="unsupported"?state:{release(){}};};
  expect(laneHeldByBuildV1(base,{lock,census:()=>row.census})??null,row.name).toBe(row.expect);
 }
});

test("a live process that works inside the lane keeps it, and the lane goes once the process ended",async()=>{
 if(process.platform!=="darwin"&&process.platform!=="linux")return;
 const root=mkdtempSync(join(tmpdir(),"lane-root-"));roots.push(root);
 const base=join(root,"l","p1");mkdirSync(join(base,"debug","build"),{recursive:true});mkdirSync(join(root,"locks"),{recursive:true});
 const child=spawn("sleep",["30"],{cwd:join(base,"debug"),stdio:"ignore"});
 try{
  await new Promise(done=>setTimeout(done,300));
  expect(laneProcessFilesV1(base).cwd).toBe(true);
  expect(laneHeldByBuildV1(base)).toBe("cwd");
 }finally{child.kill();await new Promise(done=>child.once("exit",done));}
 expect(laneProcessFilesV1(base)).toEqual({cwd:false,open:false});
 expect(laneHeldByBuildV1(base)).toBeUndefined();
});

const born=(id:string,locked:boolean):string=>{
 const root=mkdtempSync(join(tmpdir(),"lane-claim-"));roots.push(root);
 mkdirSync(join(root,UNIT_CACHE_POLICY_V1.layout.locks),{recursive:true});
 const base=join(root,UNIT_CACHE_POLICY_V1.layout.lanes,id);mkdirSync(join(base,"debug","build"),{recursive:true});
 if(locked)writeFileSync(join(base,"debug",".cargo-build-lock"),"");
 return root;
};
const quiet={census:()=>({cwd:false,open:false})};

test("the collection claim of a lane is refused while a compiler holds a lock below it and given when none does",()=>{
 const busy=born("p1",true);
 expect(claimLaneCollectionV1(busy,"p1",Date.now(),{...quiet,lock:()=>"held"})).toBeUndefined();
 const idle=born("p2",true),claim=claimLaneCollectionV1(idle,"p2",Date.now(),{...quiet,lock:()=>({release(){}})});
 expect(claim).toBeDefined();claim?.release();
});

test("removeLaneV1 keeps the files of a lane a build holds and removes the same lane when nothing holds it",()=>{
 const root=born("p9",true),base=join(root,UNIT_CACHE_POLICY_V1.layout.lanes,"p9");
 expect(removeLaneV1(root,"p9","lane",Date.now(),undefined,{...quiet,lock:()=>"held"})).toBe(false);
 expect(existsSync(join(base,"debug",".cargo-build-lock"))).toBe(true);
 expect(removeLaneV1(root,"p9","lane",Date.now(),undefined,{...quiet,lock:()=>({release(){}})})).toBe(true);
 expect(existsSync(base)).toBe(false);
});

test("a build that begins during retention prevents removal",()=>{
 const root=born("p8",true),base=join(root,UNIT_CACHE_POLICY_V1.layout.lanes,"p8");let held=false;
 const ports={...quiet,lock:()=>held?"held" as const:{release(){}}};
 expect(removeLaneV1(root,"p8","lane",Date.now(),()=>{held=true;},ports)).toBe(false);
 expect(existsSync(base)).toBe(true);
});

test("a failing holder probe releases the collection claim",()=>{
 const root=born("p7",true);expect(()=>claimLaneCollectionV1(root,"p7",Date.now(),{lock:()=>{throw Error("probe failed");}})).toThrow("probe failed");
 const claim=claimLaneCollectionV1(root,"p7",Date.now(),{...quiet,lock:()=>({release(){}})});expect(claim).toBeDefined();claim?.release();
});
