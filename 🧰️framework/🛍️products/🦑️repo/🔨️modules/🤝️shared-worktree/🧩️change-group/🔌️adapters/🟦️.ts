/** 🔌️ The ports of the guard and of `change publish` on this machine: the fleet journals say what was received, the file lists of the last good tools what the tools reach, and the tool check runs as a child process.
 * @see ../🛡️guard/🟦️.ts
 * @see ../🧰️tool-gate/🟦️.ts
 * @see ../🚦️gate/🛰️fleet/🟦️.ts */
import {existsSync,readdirSync,readFileSync,statSync} from "node:fs";
import {join} from "node:path";
import {resolveReferenceV1} from "../../🧩️missing-half/🟦️.ts";
import {blobPathV1} from "../../📒️journal/🟦️.ts";
import {journalIndexV1,type JournalIndexV1} from "../📇️journal-index/🟦️.ts";
import {gateFleetPortsV1} from "../🚦️gate/🛰️fleet/🟦️.ts";
import {compileGateV1,type CompileGateV1} from "../🚦️gate/🚪️release/🟦️.ts";
import {guardJournalV1,guardMachineV1,type GuardJournalV1,type GuardWiringV1} from "../🛡️guard/🟦️.ts";
import {toolReadLastGoodV1} from "../🧰️tool-check/🔌️builder/🟦️.ts";
import {toolGateV1,type ToolGatePortsV1,type ToolGateV1,type ToolProblemV1} from "../🧰️tool-gate/🟦️.ts";
import {CHANGE_GROUP_POLICY_V1} from "../🟦️.ts";

const RUNNER=join(import.meta.dir,"..","🧰️tool-gate","🏃️run","📜️script.ts");

const LITERAL=/["'`](\.\.?\/[^"'`\n]*)["'`]/gu;

/** 🧶️ What the files of the last good tools name by a relative literal, present or not; a file is read again only when it changed. */
function namedByV1(root:string):(paths:readonly string[])=>ReadonlySet<string>{
 const read=new Map<string,Readonly<{stamp:string;targets:readonly string[]}>>();
 return paths=>{
  const named=new Set<string>();
  for(const importer of paths){
   let stamp:string;
   try{const info=statSync(join(root,importer));stamp=`${info.mtimeMs}-${info.size}`;}catch{continue;}
   let found=read.get(importer);
   if(found?.stamp!==stamp){
    const targets=[...readFileSync(join(root,importer),"utf8").matchAll(LITERAL)].flatMap(match=>{const target=resolveReferenceV1(importer,match[1]!);return target===undefined?[]:[target,`${target}.ts`,`${target}.tsx`,`${target}/index.ts`,`${target}/🟦️.ts`];});
    read.set(importer,found={stamp,targets});
   }
   for(const target of found.targets)named.add(target);
  }
  return named;
 };
}

/** 🧰️ The gate ports over one checkout: a file is reached when the last good tools hold it or one of their files names it. The file lists are read again after `toolReachMilliseconds`. */
export function toolGatePortsV1(root:string,now:()=>number=Date.now):ToolGatePortsV1{
 let last:ReturnType<typeof toolReadLastGoodV1>|undefined,named:ReadonlySet<string>|undefined,readAt=0;
 const namedBy=namedByV1(root);
 return{
  reaches(path){
   if(last===undefined||now()-readAt>=CHANGE_GROUP_POLICY_V1.toolReachMilliseconds){last=undefined;const read=toolReadLastGoodV1(root);if(read.entries===0)throw new Error("no last good tools");last=read;named=undefined;readAt=now();}
   return last.has(path)||(named??=namedBy(last.paths())).has(path);
  },
  async check(members,signal){
   const child=Bun.spawn([process.execPath,RUNNER],{stdin:new Blob([JSON.stringify({root,members})]),stdout:"pipe",stderr:"pipe",signal});
   const[out,error,code]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
   if(code!==0)throw new Error(error.trim()||`exit ${code}`);
   const{findings}=JSON.parse(out.trim().split("\n").at(-1)!) as {findings:{path:string;line:number;target:string|null;kind:string}[]};
   return findings.map((row):ToolProblemV1=>({path:row.path,target:row.target,reason:`tool:${row.kind} ${row.target??""} <- ${row.path}`}));
  }
 };
}

const UNSENDABLE=new Set(["exists","rival","replayed","refused","unreachable"]);

/** 🆕️ The questions about new files: git's index, read only, and the verdicts the courier of the hub put into the store. */
export function guardNewV1(root:string,store:string):Pick<GuardJournalV1,"tracked"|"refused">{
 const tracked=new Set<string>(),verdicts=new Map<string,Readonly<{stamp:number;rows:ReadonlyMap<string,string>}>>();
 return{
  tracked(paths){
   const unknown=paths.filter(path=>!tracked.has(path));
   if(unknown.length>0){
    const found=Bun.spawnSync(["git","--no-optional-locks","--literal-pathspecs","-C",root,"ls-files","-z","--",...unknown],{env:Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("GIT_"))) as Record<string,string>});
    for(const path of found.exitCode===0?found.stdout.toString("utf8").split("\0"):unknown)if(path!=="")tracked.add(path);
   }
   return new Set(paths.filter(path=>tracked.has(path)));
  },
  refused(path,sha256){
   const origins=join(store,"v1","origins");
   let names:string[];
   try{names=readdirSync(origins).filter(name=>name.endsWith("-server")&&!name.startsWith("."));}catch{return undefined;}
   for(const name of names){
    try{
     const file=join(origins,name,"courier-verdicts.json"),stamp=statSync(file).mtimeMs;
     let held=verdicts.get(name);
     if(held?.stamp!==stamp)verdicts.set(name,held={stamp,rows:new Map((JSON.parse(readFileSync(file,"utf8")) as {rows:{path:string;sha256:string;verdict:string}[]}).rows.filter(row=>UNSENDABLE.has(row.verdict)).map(row=>[`${row.path}\0${row.sha256}`,row.verdict]))});
     const verdict=held.rows.get(`${path}\0${sha256}`);
     if(verdict!==undefined)return verdict;
    }catch{}
   }
   return undefined;
  }
 };
}

const SCRIPT=/\.(?:ts|tsx|mts|mjs|js)$/u;

/** 🕰️ The text of a file before the unsent edit of this machine: the newest journal version, `null` when there was none, `undefined` when its bytes are not at hand. A file the journals never named is read from git's last commit, read only. */
export function previousTextV1(root:string,store:string,index:Pick<JournalIndexV1,"history">,path:string):string|null|undefined{
 const last=index.history(path).at(-1);
 if(last!==undefined){
  if(last.operation==="delete")return null;
  if(last.sha256===null)return undefined;
  try{return readFileSync(blobPathV1(store,last.sha256),"utf8");}catch{return undefined;}
 }
 const found=Bun.spawnSync(["git","--no-optional-locks","-c","core.fsmonitor=false","-C",root,"show",`HEAD:${path}`],{env:Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("GIT_"))) as Record<string,string>});
 return found.exitCode===0?found.stdout.toString("utf8"):null;
}

/** 🧱️ The compile gate over the fleet: the workers lay the author's bytes over the newest journal version of each path, and neither this machine nor a hub is ever asked to compile. */
function compilePortV1(root:string,store:string,self:readonly string[],index:JournalIndexV1):CompileGateV1{
 const hubs=():readonly string[]=>{try{return readdirSync(join(store,"v1","origins")).filter(name=>name.endsWith("-server"));}catch{return [];}};
 const published=(path:string):string|null=>{const last=index.history(path).at(-1);return last===undefined||last.operation==="delete"?null:last.sha256;};
 return compileGateV1(root,members=>gateFleetPortsV1({root,environment:process.env,members,published,previous:path=>previousTextV1(root,store,index,path),scripts:()=>index.paths(0).filter(path=>SCRIPT.test(path)),journaled:()=>index.paths(0),avoid:[...new Set([...self,...hubs()])]}),Date.now,true);
}

/** 🛡️ Journal, compile gate and tool gate of this machine; without a fleet store every change counts as own. */
export function guardPortsV1(root:string,origin:string=guardMachineV1()):Readonly<{journal?:GuardWiringV1;tools:ToolGateV1}>{
 let machine:{originId?:string;storeRoot?:string}={};
 try{machine=JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as typeof machine;}catch{}
 const tools=toolGateV1(root,toolGatePortsV1(root)),store=machine.storeRoot;
 if(store===undefined||!existsSync(store))return{tools};
 const index=journalIndexV1(store,{horizonMs:CHANGE_GROUP_POLICY_V1.journalHorizonMilliseconds});
 return{journal:{...guardJournalV1(index,origin),...guardNewV1(root,store),compile:compilePortV1(root,store,[origin,...machine.originId===undefined?[]:[machine.originId]],index)},tools};
}
