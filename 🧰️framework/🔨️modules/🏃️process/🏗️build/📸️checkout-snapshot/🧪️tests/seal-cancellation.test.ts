import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,readdir,readFile,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {captureCheckoutSnapshotV1,checkoutSnapshotBaseV1} from "../🟦️.ts";
import cases from "./seal-cancellation.json" with {type:"json"};

test.each(cases)("cancellation during seal preserves $expectedPublications existing generations",async row=>{
 const scratch=await mkdtemp(join(tmpdir(),"seal-")),workspace=join(scratch,"w"),state=join(scratch,"m");
 const name="input",bytes="physical source",stop=new AbortController(),reason=Error("stop during seal");
 try{
  await mkdir(workspace);await writeFile(join(workspace,name),bytes);
  const environment={SEMIO_LAND_CACHE:join(scratch,"base")},request={workspace,state,environment,entries:[name],retention:{minimumFreeBytes:0},observation:{settleMilliseconds:0}};
  const prior=row.prior?await captureCheckoutSnapshotV1(request):undefined;
  const digest=createHash("sha256").update(bytes).digest("hex");
  const receipt=prior?await readFile(join(prior.root,".snapshot.json")):undefined;
  await expect(captureCheckoutSnapshotV1({...request,signal:stop.signal,onProgress:event=>{if(event.phase==="seal")stop.abort(reason);}})).rejects.toBe(reason);
  const entries=await readdir(checkoutSnapshotBaseV1(workspace,environment));
  expect(entries.filter(entry=>!entry.startsWith(".")).length).toBe(row.expectedPublications);
  expect(entries.some(entry=>entry.startsWith(".t"))).toBe(false);
  if(prior){
   expect(await readFile(join(prior.root,".snapshot.json"))).toEqual(receipt!);
   expect((await readFile(join(prior.root,".snapshot.rows"),"utf8")).split("\t")[2]).toBe(digest);
  }
 }finally{await rm(scratch,{recursive:true,force:true});}
});
