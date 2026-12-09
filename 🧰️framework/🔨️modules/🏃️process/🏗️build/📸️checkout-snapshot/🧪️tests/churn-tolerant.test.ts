import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {appendFileSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {captureCheckoutSnapshotV1,readCheckoutSnapshotRowsV1} from "../🟦️.ts";
import plan from "./churn-tolerant.json" with {type:"json"};

const sha=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");
const arrange=()=>{
 const scratch=mkdtempSync(join(tmpdir(),"churn-")),workspace=join(scratch,"w");
 for(const folder of plan.folders)for(let index=0;index<plan.files/plan.folders.length;index++){mkdirSync(join(workspace,folder,"d"+index%8),{recursive:true});writeFileSync(join(workspace,folder,"d"+index%8,"f"+index+".txt"),"v0 "+folder+index+"\n");}
 return {scratch,workspace,request:{workspace,state:join(scratch,"m"),environment:{SEMIO_LAND_CACHE:join(scratch,"base")},entries:plan.folders,retention:{minimumFreeBytes:0},observation:{settleMilliseconds:0},settle:false as const}};
};
const churn=(workspace:string,budget:number)=>{
 let edits=0;const files=plan.folders.flatMap(folder=>readdirSync(join(workspace,folder),{recursive:true,withFileTypes:true}).filter(entry=>entry.isFile()).map(entry=>join(entry.parentPath,entry.name)));
 return async()=>{for(let step=0;step<2&&edits<budget;step++,edits++)appendFileSync(files[(edits*7)%files.length]!,"edit "+edits+"\n");};
};

test("tolerant capture converges under finite churn and holds the final bytes of every file",async()=>{
 const {scratch,workspace,request}=arrange();
 try{
  const snapshot=await captureCheckoutSnapshotV1({...request,churn:"tolerant",afterCopy:churn(workspace,plan.budget)});
  for(const [path,digest] of await readCheckoutSnapshotRowsV1(snapshot.root)){
   const live=join(workspace,...path.split("/")),staged=readFileSync(join(snapshot.root,...path.split("/")));
   expect(digest).toBe(sha(staged));expect(sha(readFileSync(live))).toBe(digest);
  }
  expect(snapshot.files).toBe(plan.files);
 }finally{rmSync(scratch,{recursive:true,force:true});}
});

test("tolerant capture completes under endless churn with every captured file internally consistent",async()=>{
 const {scratch,workspace,request}=arrange();
 try{
  const snapshot=await captureCheckoutSnapshotV1({...request,churn:"tolerant",afterCopy:churn(workspace,plan.endlessBudget)});
  expect(snapshot.files).toBe(plan.files);
  for(const [path,digest] of await readCheckoutSnapshotRowsV1(snapshot.root))expect(digest).toBe(sha(readFileSync(join(snapshot.root,...path.split("/")))));
 }finally{rmSync(scratch,{recursive:true,force:true});}
});

test("a declared closure keeps unrelated folders unobserved",async()=>{
 const {scratch,request}=arrange();
 try{
  const snapshot=await captureCheckoutSnapshotV1({...request,churn:"tolerant",closure:plan.closure});
  expect([...(await readCheckoutSnapshotRowsV1(snapshot.root)).keys()].every(path=>path.startsWith("keep/"))).toBe(true);
  expect(snapshot.files).toBe(plan.files/plan.folders.length);
 }finally{rmSync(scratch,{recursive:true,force:true});}
});
