import {mkdtemp, mkdir, writeFile, rm} from "node:fs/promises";
import {join, relative} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {strict as assert} from "node:assert";
const ticket=fileURLToPath(new URL(".",import.meta.url));
const root=await mkdtemp(join(ticket,"🗑️generated","p-"));
const workspace=join(root,"w"),state=join(root,"s");
const modulePath="🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
const {captureCheckoutSnapshotV1}=await import(pathToFileURL(join(process.cwd(),modulePath)).href);
const count=512,readCounts=new Map<string,number>();
try {
 await mkdir(join(workspace,"src"),{recursive:true});
 for(let i=0;i<count;i++)await writeFile(join(workspace,"src",String(i)),String(i));
 const began=performance.now();
 const snapshot=await captureCheckoutSnapshotV1({workspace,state,entries:["src","manifest"],fresh:true,readOnly:false,retention:{minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en"},
  observation:{now:()=>Date.now()+60000,settleMilliseconds:0,sleep:async()=>{},onRetry:()=>{}},
  afterCopy:async(path:string)=>{
   const name=relative(workspace,path);
   readCounts.set(name,(readCounts.get(name)??0)+1);
   if(name===join("src","0"))await writeFile(join(workspace,"manifest"),"new");
  }});
 assert.equal(snapshot.files,count+1);
 assert.equal(readCounts.size,count+1);
 assert([...readCounts.values()].every(value=>value===1));
 assert.equal(snapshot.attempts,2);
 console.log(JSON.stringify({initialFiles:count,addedFiles:1,attempts:snapshot.attempts,physicalCopies:[...readCounts.values()].reduce((a,b)=>a+b),milliseconds:performance.now()-began}));
} finally {await rm(root,{recursive:true,force:true});}
