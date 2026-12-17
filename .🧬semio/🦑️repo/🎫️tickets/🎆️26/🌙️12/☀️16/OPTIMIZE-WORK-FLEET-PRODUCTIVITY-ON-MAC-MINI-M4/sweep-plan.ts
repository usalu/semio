import {existsSync,mkdirSync,readFileSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {compileIgnoreV1,scanSharedV1,sharedV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts";
import {call} from "./mesh-call.mjs";

const root="/Users/ueli/Documents/semio",here=import.meta.dir,out=process.env.SWEEP_OUT??join(here,"🗑️generated");mkdirSync(out,{recursive:true});
const [origin,mode="plan"]=process.argv.slice(2),ignore=compileIgnoreV1(readFileSync(join(root,".gitignore"),"utf8"));
const treeFile=join(out,"coordinator-tree.json");

async function coordinatorTree():Promise<Map<string,number>>{
 if(existsSync(treeFile)&&Date.now()-statSync(treeFile).mtimeMs<6*60_000)return new Map(JSON.parse(readFileSync(treeFile,"utf8")) as [string,number][]);
 const scan=await scanSharedV1(root,ignore),rows=scan.entries.filter(entry=>entry.kind==="file").map(entry=>[entry.path.normalize("NFC"),entry.bytes] as [string,number]);
 writeFileSync(treeFile,JSON.stringify(rows));return new Map(rows);
}

async function listWorker(){
 const files:{path:string;bytes:number;mtimeMs:number}[]=[];let pending=[""],calls=0,missing=0;
 while(pending.length>0){
  const batch=pending.splice(0,1500),answer=await call(origin,"listing",{dirs:batch},180),result=answer.answer?.result;
  if(answer.status!==0||result===undefined)throw Error(`listing ${origin}: ${answer.status} ${answer.error} ${JSON.stringify(answer.answer)?.slice(0,200)}`);
  calls++;pending.push(...result.rest);
  for(const row of result.rows){
   if(row.error!==undefined){missing++;continue;}
   if(row.dir!==""&&row.entries.some((entry:any[])=>entry[0]===".git"))continue;
   for(const [name,kind,bytes,mtimeMs] of row.entries as [string,string,number,number][]){
    const path=row.dir===""?name:`${row.dir}/${name}`;
    if(kind==="d"){if(sharedV1(path,true,ignore))pending.push(path);}
    else if((kind==="f"||kind==="l")&&sharedV1(path.normalize("NFC"),false,ignore)&&sharedV1(path,false,ignore))files.push({path,bytes,mtimeMs});
   }
  }
 }
 return {files,calls,missing};
}

const known=await coordinatorTree(),listed=await listWorker();
const diffMode=process.env.SWEEP_DIFF==="1",quiet=Date.now()-10*60_000;
const local=listed.files.filter(file=>!known.has(file.path.normalize("NFC")));
const differing=listed.files.filter(file=>{const size=known.get(file.path.normalize("NFC"));return size!==undefined&&size!==file.bytes&&file.mtimeMs<quiet;});
const targets=diffMode?[...local,...differing]:local;
const plan={origin,at:new Date().toISOString(),coordinatorFiles:known.size,workerFiles:listed.files.length,calls:listed.calls,unlisted:listed.missing,localOnly:local.length,differing:differing.length,differingSample:differing.slice(0,10).map(file=>file.path),bytes:local.reduce((sum,file)=>sum+file.bytes,0),sample:local.slice(0,15).map(file=>file.path)};
writeFileSync(join(out,`${origin}.plan.json`),JSON.stringify({...plan,local,differing}));
const report:any={plan,swept:[]};
if(mode==="sweep"){
 const stamp=`${Date.now()}-sweep`;
 for(let at=0;at<targets.length;at+=2000){
  const answer=await call(origin,"sweep-lost",{stamp,rows:targets.slice(at,at+2000)},300),result=answer.answer?.result;
  if(answer.status!==0||result===undefined)throw Error(`sweep ${origin}: ${answer.status} ${answer.error} ${JSON.stringify(answer.answer)?.slice(0,300)}`);
  report.swept.push({moved:result.moved,bytes:result.bytes,missing:result.missing,changed:result.changed,exists:result.exists,refused:result.refused,failed:result.failed,samples:result.samples});
 }
 report.stamp=stamp;
}
console.log(JSON.stringify(report));
