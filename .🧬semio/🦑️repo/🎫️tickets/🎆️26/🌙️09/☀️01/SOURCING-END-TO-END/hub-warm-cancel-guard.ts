/** 🛡️ Exact current Hub handover guard; default is read-only. */
import {execFileSync,spawnSync} from "node:child_process";
import {closeSync,existsSync,lstatSync,openSync,readFileSync,readSync,readdirSync,realpathSync,statSync} from "node:fs";
import {createHash} from "node:crypto";
import {createServer,type Server} from "node:net";
import {join,resolve} from "node:path";
import {eligibleV1,executeV1,hasNativeProducerV1,type EvidenceV1} from "./hub-warm-guard-policy.ts";

const root=resolve(import.meta.dir,"../../../../../../.."),ownerRoot=join(import.meta.dir,"🗑️generated/hub-repaired-local-trace-dec16-owner"),cache=join(root,".cache/b/r/m/u"),leaseDirectory=join(root,".cache/b/l/m/data"),scratchBase=join(root,".cache/b/o/a/ts/7863ea121feb61c44c58ccc421cdfcd0"),birth="Wed Dec 16 18:58:19 2026";
const lane=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts"));
const leases=await import(join(root,"🧰️framework/🔨️modules/🏃️process/🔒️leases/📋️status/🟦️.ts"));
const proc=(pid:number,field:string)=>execFileSync("ps",["-p",String(pid),"-o",field+"="],{encoding:"utf8",timeout:5000}).trim();
const inode=(path:string)=>{const s=lstatSync(path,{bigint:true});if(s.isSymbolicLink()||!s.isDirectory())throw Error("physical directory required");return s.dev+":"+s.ino;};
const children=(path:string)=>{try{return readdirSync(path).filter(x=>/^[a-f0-9]{16}$/u.test(x));}catch{return [];}};
function stage(){
 const matches:{scratch:string;path:string;identity:string}[]=[];
 for(const mode of ["release","prototype"]){const parent=join(scratchBase,mode,"tmp");for(const nonce of children(parent)){const scratch=join(parent,nonce),phases=join(scratch,"data/trusted-catalog/phase-work");let ids:string[];try{ids=readdirSync(phases).filter(x=>/^[a-f0-9]{32}$/u.test(x));}catch{continue;}for(const id of ids){const path=join(phases,id,"staging/packages/stdio");try{const physical=realpathSync(path);if(physical!==path)continue;const identity=inode(scratch)+"/"+inode(path);matches.push({scratch,path,identity});}catch{}}}}
 if(matches.length!==1)throw Error("one exact live stdio stage required");const found=matches[0]!;
 const resource="artifact-scratch-private:"+createHash("sha256").update(found.scratch).digest("hex"),report=leases.readLeaseReportV1(leaseDirectory,process.env,Date.now(),0);
 if(!report.holders.some((row:{resource:string;pid:number;mode:string})=>row.resource===resource&&row.pid===6078&&row.mode==="exclusive"))throw Error("owner scratch lease required");
 return found;
}
function nativeLog(){const path=join(ownerRoot,"owner.log"),s=lstatSync(path,{bigint:true});if(!s.isFile()||s.isSymbolicLink())throw Error("owner log required");const fd=openSync(path,"r");try{const count=Math.min(Number(s.size),8*1024*1024),buffer=Buffer.alloc(count),n=readSync(fd,buffer,0,count,Number(s.size)-count);const complete=hasNativeProducerV1(buffer.subarray(0,n).toString("utf8"),lane.lanePathsV1(cache,"q369692").base);const open=spawnSync("lsof",["-nP","-a","-p","6078","-d","1,2","-Ffin"],{encoding:"utf8",timeout:5000}),fields=open.stdout.split("\n"),match=(fd:string)=>{const index=fields.indexOf("f"+fd);return index>=0&&fields[index+1]==="i"+s.ino&&fields[index+2]==="n"+path;};return {identity:s.dev+":"+s.ino,complete,ownerBound:open.status===0&&match("1")&&match("2")};}finally{closeSync(fd);}}
function listener(reserved:boolean){const result=spawnSync("lsof",["-nP","-t","-iTCP:8789","-sTCP:LISTEN"],{encoding:"utf8",timeout:5000});if(result.error)return false;const ids=result.stdout.trim().split(/\s+/u).filter(Boolean).map(Number);return reserved?result.status===0&&ids.length===1&&ids[0]===process.pid:result.status===1&&ids.length===0&&!result.stderr;}
let initialStage:string|undefined,initialLog:string|undefined,initialLane:string|undefined;
async function observe(reserved:boolean):Promise<EvidenceV1>{
 let birthMatches=false,treeMatches=false,markerMatches=false,logStable=false,nativeProducer=false,stageOwned=false,stageInodeStable=false,laneMatches=false,holdValid=false;
 try{birthMatches=proc(6077,"lstart")===birth&&proc(6078,"lstart")===birth;treeMatches=Number(proc(6078,"ppid"))===6077&&Number(proc(6077,"pgid"))===6077&&Number(proc(6078,"pgid"))===6078&&!/[TZ]/u.test(proc(6077,"state"))&&!/[TZ]/u.test(proc(6078,"state"))&&proc(6077,"command").includes("hub-local-trace-successor.py")&&proc(6078,"command").includes("dev hub http://127.0.0.1:8789 --packages stdio,stdio-text,gis,sourcing,space")&&!proc(6078,"command").includes("--source-cut");markerMatches=readFileSync(join(ownerRoot,"owner.pid"),"utf8").trim()==="6078"&&!existsSync(join(ownerRoot,"owner.exit"));const log=nativeLog();initialLog??=log.identity;logStable=initialLog===log.identity&&log.ownerBound;nativeProducer=log.complete;const current=stage();initialStage??=current.identity;stageOwned=true;stageInodeStable=initialStage===current.identity;const laneBase=lane.lanePathsV1(cache,"q369692").base,laneIdentity=inode(laneBase);initialLane??=laneIdentity;laneMatches=initialLane===laneIdentity&&statSync(laneBase).dev===16777259&&statSync(join(cache,"l")).dev===16777259;const held=lane.readLaneV1(cache,"q369692");holdValid=typeof held?.holdUntilMs==="number"&&held.holdUntilMs>Date.now();}catch{}
 return {ownerPid:6078,supervisorPid:6077,birthMatches,treeMatches,markerMatches,logStable,nativeProducer,stageOwned,stageInodeStable,listenerAbsent:listener(reserved),laneMatches,holdValid};
}
async function reserve():Promise<Server>{const server=createServer();await new Promise<void>((ok,fail)=>{server.once("error",fail);server.listen({port:8789,host:"127.0.0.1",exclusive:true},()=>ok());});return server;}
const mode=process.argv[2]??"--verify";if(process.platform!=="darwin"||!["--verify","--cancel-exact"].includes(mode))throw Error("exact macOS guard mode required");
if(mode==="--verify"){const facts=await observe(false);console.log(JSON.stringify({version:1,eligible:eligibleV1({...facts,holdValid:true}),facts,signalsSent:false}));}
else {const before=await observe(false);if(!eligibleV1({...before,holdValid:true}))throw Error("exact preflight required before port reservation");const server=await reserve();try{const done=await executeV1({observe:()=>observe(true),hold:async()=>lane.holdLaneV1(cache,"q369692",Date.now()),signal:()=>process.kill(6078,"SIGINT")});console.log(JSON.stringify({version:1,cancelled:done}));if(!done)process.exitCode=1;}finally{await new Promise<void>(done=>server.close(()=>done()));}}
