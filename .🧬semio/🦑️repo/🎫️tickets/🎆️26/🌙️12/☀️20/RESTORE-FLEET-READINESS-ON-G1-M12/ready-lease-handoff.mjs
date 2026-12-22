import * as fs from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const base=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready");
const source=fs.readFileSync(join(base,"🟦️.ts"),"utf8"),start=source.indexOf("export function createReadyLeaseV1"),end=source.indexOf("/** 🧑️",start);
if(start<0||end<0)throw Error("lease source not found");
const {readyLeaseVerdictV1}=await import(pathToFileURL(join(base,"🌲️process-tree/🟦️.ts")).href);
const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end).replace("export function", "function"))+"\nreturn createReadyLeaseV1;";
const root=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/🗑️generated/ready-handoff");fs.mkdirSync(root,{recursive:true});
for(const kind of ["renew","release"]){
 const directory=join(root,kind);fs.mkdirSync(directory,{recursive:true});let now=1000,armed=false,inside=false,result;const file=join(directory,"lease.json");
 const takeover=()=>{if(!armed||inside)return;armed=false;inside=true;now=2000;result=b.acquire();inside=false;};
 const renameSync=(from,to)=>{if(kind==="renew"&&to===file)takeover();fs.renameSync(from,to)};
 const rmSync=(path,options)=>{if(kind==="release"&&path===file)takeover();fs.rmSync(path,options)};
 const create=new Function("join","P","processPidExistsV1","readyProcessStartSyncV1","readyLeaseVerdictV1","readFileSync","writeFileSync","mkdirSync","statSync","rmSync","renameSync",code)(join,{leaseName:"lease.json",leaseStaleMilliseconds:100},()=>true,()=>null,readyLeaseVerdictV1,fs.readFileSync,fs.writeFileSync,fs.mkdirSync,fs.statSync,rmSync,renameSync);
 const a=create({directory,owner:"old",pid:1,startMs:1000,now:()=>now,alive:()=>true,startOf:()=>null}),b=create({directory,owner:"new",pid:2,startMs:2000,now:()=>now,alive:()=>true,startOf:()=>null});
 if(a.acquire()!=="own")throw Error("initial lease failed");armed=true;const oldResult=a[kind]();let owner=null;try{owner=JSON.parse(fs.readFileSync(file,"utf8")).owner}catch{};
 console.log(JSON.stringify({kind,takeover:result,oldResult:oldResult??null,finalOwner:owner}));if(result!=="own"||owner==="new")process.exitCode=1;
}
fs.rmSync(root,{recursive:true,force:true});
