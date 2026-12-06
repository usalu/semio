import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const repository=process.cwd(),ticket=import.meta.dir,generated=join(ticket,"🗑️generated");
const build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const cut=resolve(repository,".cache/s/9d433f7208eb"),source=join(cut,build);
const sum=(path:string)=>createHash("sha256").update(readFileSync(path)).digest("hex");
const receiptPath=join(cut,".snapshot.json"),receiptHash=sum(receiptPath);
const policy=JSON.parse(readFileSync(join(repository,build,"📸️snapshot/🔣️.json"),"utf8"));
const limits={...policy,roots:["📸️snapshot","🌐️remote-execution","🔧️tools"],rustRoots:[],rootInputs:[]};
const load=(path:string)=>import(pathToFileURL(join(repository,path)).href);
const {snapshotAcquireV1}=await load(build+"/📸️snapshot/⏩️advance/🟦️.ts");
const {repoProfileV1}=await load(build+"/⏱️profile/🟨️.mjs");
const {storeGateV1}=await load("🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts");
const scratch=mkdtempSync(join(generated,"scoped-snapshot-")),store=join(scratch,"store"),base=join(scratch,"base");
try{
 mkdirSync(store);await storeGateV1.settle(store);
 const start=performance.now();
 const result=await snapshotAcquireV1({root:source,lane:"probe",mode:"root",base,build:true},{store,base,heavyMembers:[],...process.env.SEMIO_SCOPED_SCALAR==="1"?{afterCopy:()=>{}}:{},link:async()=>{}},limits);
 const summary=repoProfileV1().summary();
 if(!result?.consistent||result.files<1)throw Error("Expected consistent physical scoped snapshot");
 if(sum(receiptPath)!==receiptHash)throw Error("Source receipt changed");
 const report={sourceReceiptSha256:receiptHash,sourceRoots:limits.roots,scope:"private cold fixture; live-resource linking intentionally omitted",actor:process.env.SEMIO_TOOL_SOURCE_SNAPSHOT,result,wallMilliseconds:Math.round(performance.now()-start),profile:summary};
 writeFileSync(join(generated,process.env.SEMIO_SCOPED_CAPTURE_OUTPUT??"routes/scoped-snapshot-capture-profile-v2.json"),JSON.stringify(report,null,2)+"\n");
 console.log(JSON.stringify({files:result.files,seconds:result.seconds,wallMilliseconds:report.wallMilliseconds,phases:summary.rows}));
}finally{rmSync(scratch,{recursive:true,force:true});}
