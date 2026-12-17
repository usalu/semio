import{expect,test}from"bun:test";
import{testScratchRootV1}from"../../../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import{createHash}from"node:crypto";
import{chmodSync,existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{type ResourceLeaseControl}from"../../../../../../../../🔒️leases/🟦️.ts";
import{healNativeProcessBootV1,settleNativePartitionPublicationV1,nativeBootLedgerDirectoryV1,type NativeBootHostV1}from"../../🩺️heal/🟦️.ts";
import{nativeBootLedgerPathV1}from"../../🟦️.ts";

const BOOT="1E4A0CBE-3710-481F-9614-F8F1FCBD61D0";
const scratch=()=>{const base=testScratchRootV1("heal");mkdirSync(base,{recursive:true});return realpathSync(mkdtempSync(join(base,"hl-")));};
const sha=(text:string|Buffer)=>createHash("sha256").update(text).digest("hex");
function control(published:string[]=[]):ResourceLeaseControl{return{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:progress=>{published.push(progress.resource);},yieldContinuation:async()=>{}};}

test("dead tickets are recovered once per process",async()=>{
 const root=scratch();try{
  const leaseDirectory=join(root,".cache","b","c"),queue=join(leaseDirectory,"a".repeat(64)+".queue"),b36=(n:number,w:number)=>n.toString(36).padStart(w,"0");
  mkdirSync(join(leaseDirectory,"claims"),{recursive:true});mkdirSync(queue);
  const dead=`${b36(Date.now()-3*86400000,10)}-${b36(8903,7)}-Qk3v8XhT2mZpLw0aYcR1dg`,live=`${b36(Date.now()+60000,10)}-${b36(4410,7)}-n1HfT9sLd0QwYb7xKa2VcA`;
  writeFileSync(join(queue,dead),"{}");writeFileSync(join(queue,live),"{}");
  const published:string[]=[],owner=control(published),host:NativeBootHostV1={clock:async()=>({bootSession:BOOT,bootEpochMs:Date.now()})};
  await healNativeProcessBootV1({leaseDirectory,control:owner,host});
  expect(readdirSync(queue)).toEqual([live]);expect(published.some(row=>row.startsWith("boot-recovery:commit:"))).toBe(true);
  await healNativeProcessBootV1({leaseDirectory,control:owner,host});expect(readdirSync(queue)).toEqual([live]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a failing recovery never blocks the caller but a cancelled one always propagates",async()=>{
 const root=scratch();try{
  const leaseDirectory=join(root,"ws",".cache","b","c");mkdirSync(join(leaseDirectory,"claims"),{recursive:true});
  const published:string[]=[],host:NativeBootHostV1={clock:async()=>{throw Error("clock unavailable");}};
  await healNativeProcessBootV1({leaseDirectory,control:control(published),host});
  expect(published.some(row=>row.startsWith("boot-recovery:failed:clock unavailable"))).toBe(true);
  const other=join(root,"other",".cache","b","c");mkdirSync(join(other,"claims"),{recursive:true});const controller=new AbortController();controller.abort(Error("stop"));
  await expect(healNativeProcessBootV1({leaseDirectory:other,control:{...control(),signal:controller.signal},host})).rejects.toThrow("stop");
 }finally{rmSync(root,{recursive:true,force:true});}
});

function publication(root:string,stage:"rolled-back"|"unknown"){
 mkdirSync(root,{recursive:true});const receipt=Buffer.from('{"version":1,"generation":"old"}\n'),base=join(root,".publication");mkdirSync(base,{mode:0o700});chmodSync(base,0o700);
 const put=(name:string,bytes:Buffer|string)=>{writeFileSync(join(base,name),bytes,{mode:0o600});chmodSync(join(base,name),0o600);};
 writeFileSync(join(root,"image.json"),receipt,{mode:0o600});chmodSync(join(root,"image.json"),0o600);put("intent.json",JSON.stringify({version:1,receiptSha256:sha(receipt)})+"\n");
 if(stage==="unknown")put("stranger.txt","x");
 return receipt;
}

test("publication residue of a killed publisher is settled under the held lease and unknown residue is refused with its reason",async()=>{
 const root=scratch();try{
  const leaseDirectory=join(root,".cache","b","c"),directory=join(root,"p"),published:string[]=[],host:NativeBootHostV1={clock:async()=>({bootSession:BOOT,bootEpochMs:Date.now()})};
  mkdirSync(leaseDirectory,{recursive:true});const old=publication(directory,"rolled-back");
  await settleNativePartitionPublicationV1({directory,leaseDirectory,control:control(published),host});
  expect(existsSync(join(directory,".publication"))).toBe(false);expect(published.some(row=>row.startsWith("boot-recovery:step:"))).toBe(true);expect(readdirSync(directory)).toEqual(["image.json"]);expect(old.length).toBeGreaterThan(0);
  const unknown=join(root,"q");publication(unknown,"unknown");
  await expect(settleNativePartitionPublicationV1({directory:unknown,leaseDirectory,control:control(),host})).rejects.toThrow("retained publication residue of "+unknown+": unknown-shape");
  expect(readdirSync(join(unknown,".publication")).sort()).toEqual(["intent.json","stranger.txt"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});



test("recovery failure retains bounded actual phase provenance",async()=>{
 const rows=await Bun.file(new URL("./failure-phase.json",import.meta.url)).json() as {failure:string;phase:string;message:string}[];
 for(const row of rows){const root=scratch();try{
  const leaseDirectory=join(root,".cache","b","c"),published:string[]=[];mkdirSync(join(leaseDirectory,"claims"),{recursive:true});
  const host={clock:async()=>{if(row.failure==="clock")throw Error("controlled failure");return {bootSession:BOOT,bootEpochMs:Date.now()};},capture:async()=>{throw Error("unexpected host capture");}};
  await healNativeProcessBootV1({leaseDirectory,control:control(published),host,roster:async()=>{throw Error("controlled failure");}});
  expect(published).toContain("boot-recovery:failed:"+row.message+":phase:"+row.phase);
  if(row.failure==="roster")expect(existsSync(nativeBootLedgerPathV1(nativeBootLedgerDirectoryV1(leaseDirectory),leaseDirectory+"#images")+".stamp")).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}}
});
