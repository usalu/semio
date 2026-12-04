import {expect, test} from "bun:test";
import {mkdtemp, mkdir, rm, writeFile} from "node:fs/promises";
import {join, resolve} from "node:path";
import {acquireQueuedResourceLease} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {captureCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

test("capture reader blocks and releases a preparation writer, and a waiting reader cancels", async () => {
 const base=resolve(import.meta.dir,"🗑️generated"); await mkdir(base,{recursive:true}); const area=await mkdtemp(join(base,"lease-")),root=join(area,"w"),directory=join(area,"l"),state=join(area,"s");
 await mkdir(root); await writeFile(join(root,"Cargo.toml"),"[workspace]\n");
 const signal=new AbortController().signal,resource="cargo-preparation:"+root,reader=await acquireQueuedResourceLease({directory,resource,mode:"shared",owner:"capture",signal});
 let waiting=false,writerGranted=false,readerHeld=true,writerHeld=false;
 const writer=acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:"writer",signal,onWait:()=>{waiting=true;}}).then(value=>{writerGranted=true;return value;});
 try {
  const until=Date.now()+5000; while(!waiting&&Date.now()<until) await Bun.sleep(10); expect(waiting).toBe(true); expect(writerGranted).toBe(false);
  const snapshot=await captureCheckoutSnapshotV1({workspace:root,state,entries:["Cargo.toml"],signal,environment:{SEMIO_LANGUAGE:"en"},retention:{minimumFreeBytes:0}}); expect(snapshot.files).toBe(1); expect(writerGranted).toBe(false);
  reader.release(); readerHeld=false; const exclusive=await writer; writerHeld=true;
  try {const abort=new AbortController();let blocked=false;const pending=acquireQueuedResourceLease({directory,resource,mode:"shared",owner:"cancel",signal:abort.signal,onWait:()=>{blocked=true;}});void pending.catch(()=>{});const deadline=Date.now()+5000;while(!blocked&&Date.now()<deadline)await Bun.sleep(10);expect(blocked).toBe(true);abort.abort(new Error("cancel capture"));await expect(pending).rejects.toThrow();}finally{exclusive.release();writerHeld=false;}
  const next=await acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:"after",signal});next.release();
 } finally {if(readerHeld)reader.release();if(writerHeld)(await writer).release();await rm(area,{recursive:true,force:true});}
},15000);
