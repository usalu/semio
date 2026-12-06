import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {createHash} from "node:crypto";
const ticket=import.meta.dir,g=join(ticket,"🗑️generated"),r=join(g,"routes"),root=process.cwd();
const src="🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
const cut=join(root,".cache/s/3fb83682cc83"),workspace=join(cut,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const rows=[];
for(let i=0;i<4;i++)for(const label of i%2===0?["retained","candidate"]:["candidate","retained"]){
 const owner=label==="candidate"?root:cut;
 const {captureCheckoutSnapshotV1,verifyCheckoutSnapshotV1}=await import(pathToFileURL(join(owner,src)).href);
 const materials=createHash("sha256").update(readFileSync(join(owner,src))).digest("hex");
 const state=mkdtempSync(join(g,"cc-"));
 try{
  const start=performance.now();
  const result=await captureCheckoutSnapshotV1({workspace,state,entries:["📸️snapshot","🌐️remote-execution","🔧️tools"],fresh:true,readOnly:true,observation:{settleMilliseconds:0},environment:{SEMIO_LANGUAGE:"en"}});
  const ms=performance.now()-start;
  const check=await verifyCheckoutSnapshotV1(result.root,{strictLinks:true,immutableFiles:true});
  if(!check.ok||check.extra.length||check.digest!==result.digest)throw Error(JSON.stringify(check));
  rows.push({i,label,materials,ms,digest:result.digest,files:result.files,bytes:result.bytes});
 }finally{rmSync(state,{recursive:true,force:true});}
}
const report={rows};writeFileSync(join(r,"registered-checkout-paired.json"),JSON.stringify(report));console.log(JSON.stringify(report));
