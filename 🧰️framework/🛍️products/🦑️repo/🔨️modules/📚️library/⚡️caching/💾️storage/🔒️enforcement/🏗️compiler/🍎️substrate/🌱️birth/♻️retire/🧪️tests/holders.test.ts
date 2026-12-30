import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdtempSync,mkdirSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{compilerLeftoverHoldersV1,realHolderPortsV1}from"../🫳️holders.ts";
import{HOST_COMMITMENT_HOLDERS_V1,hostCommitmentHolderNoticeV1,HostCommitmentTargetRefusedV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🚧️refusal.ts";

test("holder census reports only exact target resources and live observed processes",()=>{
 const port={leases:()=>[{resource:"native-fixed-image:/target",pid:3,command:"cargo",heldSeconds:2},{resource:"other",pid:9,command:"other",heldSeconds:4}],locks:()=>[3,4],open:()=>[4,5],process:(pid:number)=>pid===5?undefined:{command:"pid-"+pid,ageSeconds:pid}};
 const rows=compilerLeftoverHoldersV1("/lease","/target",port as never);using db=new Database(":memory:");db.exec("create table holder(pid integer,source text)");for(const [pid,source] of [[3,"lease"],[3,"lane"],[4,"lane"],[4,"open"],[5,"open"]] as const)db.query("insert into holder values (?,?)").run(pid,source);expect(rows.map(x=>x.pid)).toEqual((db.query("select distinct pid from holder where pid<>5 order by pid").all() as {pid:number}[]).map(x=>x.pid));expect(rows[0]?.sources).toEqual(["lease","lane"]);expect(rows[1]?.sources).toEqual(["lane","open"]);
});
test("held refusal includes bounded waits and holder details in both languages",()=>{const holders=[{pid:3,command:"cargo",ageSeconds:4,sources:["lease"] as const}],reason={verdict:"held" as const,holders,waitedMilliseconds:100};expect(HOST_COMMITMENT_HOLDERS_V1.pollMilliseconds).toBeGreaterThan(0);expect(HOST_COMMITMENT_HOLDERS_V1.waitMilliseconds).toBeGreaterThanOrEqual(HOST_COMMITMENT_HOLDERS_V1.pollMilliseconds);expect(hostCommitmentHolderNoticeV1("/target",holders)).toContain("cargo");const error=new HostCommitmentTargetRefusedV1("/target",reason);expect(error.reason).toBe("held");expect(error.texts.en).toContain("cargo");expect(error.texts.de).toContain("cargo");});


test("a persistently held image returns evidence after the bounded wait without retirement",async()=>{
 const {retireDeadCompilerBirthV1}=await import("../💀️birth.ts"),holders=[{pid:3,command:"cargo",ageSeconds:4,sources:["lease"] as const}];let now=0,retired=0;const control={signal:new AbortController().signal,publish:async()=>{},remainingMilliseconds:()=>null,yieldContinuation:async()=>{}} as never,ports={kind:()=>"directory",entries:()=>1,mounted:()=>true,published:()=>true,held:async()=>true,geometry:()=>{throw Error("held image inspected");},attach:async()=>false,healthy:async()=>false,detach:async()=>{retired++;return true;},remove:()=>{retired++;},quarantine:async()=>{retired++;return true;},holders:()=>holders,pause:async(ms:number)=>{now+=ms;},now:()=>now},previous=console.error;console.error=()=>{};try{const result=await retireDeadCompilerBirthV1("/target","/lease",control,{} as never,()=>true,ports as never);expect(result).toEqual({verdict:"held",holders,waitedMilliseconds:HOST_COMMITMENT_HOLDERS_V1.waitMilliseconds});expect(retired).toBe(0);}finally{console.error=previous;}
});


test("lane locks do not keep an unrelated process alive as a compiler holder after PID reuse",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-compiler-holders-"));
 const locks=join(directory,"m","u","k");mkdirSync(locks,{recursive:true});
 try {
  const pid=process.pid,old=join(locks,"prior-process.lock"),current=join(locks,"current-process.lock");
  writeFileSync(old,JSON.stringify({pid,startMs:946684800000}));
  expect(realHolderPortsV1.locks(directory)).toEqual([]);
  writeFileSync(current,JSON.stringify({pid}));
  expect(realHolderPortsV1.locks(directory)).toEqual([pid]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
