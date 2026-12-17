import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {captureHandoffV1} from "./capture-pdf-handoff.ts";

test("capture handoff holds a verified snapshot until cancellation",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Test artifact directory required");const base=await mkdtemp(join(output,"cut-handoff-")),workspace=join(base,"work"),state=join(base,"state"),abort=new AbortController(),db=new Database(":memory:");
 const {withCheckoutSnapshotV1,verifyCheckoutSnapshotV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));const {playgroundSourceEntriesV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔤️entries/🟦️.ts"));
 await mkdir(join(workspace,"pkg"),{recursive:true});await mkdir(join(workspace,".hidden"));await writeFile(join(workspace,"pkg","file.txt"),"fixture");
 let announce!:(value:any)=>void;const published=new Promise<any>(done=>announce=done);
 try{const task=captureHandoffV1(resolve(workspace),abort.signal,30000,{entries:playgroundSourceEntriesV1,excluded:new Set([".hidden"]),dependencyRoot:join(base,"deps"),isDependencyLink:()=>false,capture:(request,body)=>withCheckoutSnapshotV1({...request,state,settle:false,retention:{minimumFreeBytes:0}},body),catalog:async root=>join(root,"pkg"),emit:announce,report:()=>{}});
  const result=await published;const proof=await verifyCheckoutSnapshotV1(result.root,{strictLinks:true});expect(proof.ok).toBe(true);expect(proof.digest).toBe(result.digest);expect(result.physicalRoot).toBe(result.root);expect(result.physicalCatalog).toBe(join(result.root,"pkg"));
  const expected=db.query<{value:number},[number,number]>("select ? = ? as value").get(result.digest.length,64)!.value;expect(expected).toBe(1);abort.abort();await task;
 }finally{abort.abort();db.close();await rm(base,{recursive:true,force:true});}
},30000);
