/** 🔌️ The ports of the guard and of `change publish` on this machine: the fleet journals say what was received, the file lists of the last good tools what the tools reach, and the tool check runs as a child process.
 * @see ../🛡️guard/🟦️.ts
 * @see ../🧰️tool-gate/🟦️.ts */
import {existsSync,readdirSync,readFileSync,statSync} from "node:fs";
import {join} from "node:path";
import {resolveReferenceV1} from "../../🧩️missing-half/🟦️.ts";
import {journalIndexV1} from "../📇️journal-index/🟦️.ts";
import {guardJournalV1,guardMachineV1,type GuardJournalV1} from "../🛡️guard/🟦️.ts";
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

/** 🛡️ Journal and tool gate of this machine; without a fleet store every change counts as own. */
export function guardPortsV1(root:string,origin:string=guardMachineV1()):Readonly<{journal?:GuardJournalV1;tools:ToolGateV1}>{
 let store:string|undefined;
 try{store=(JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as {storeRoot?:string}).storeRoot;}catch{}
 const journal=store!==undefined&&existsSync(store)?{...guardJournalV1(journalIndexV1(store,{horizonMs:CHANGE_GROUP_POLICY_V1.journalHorizonMilliseconds}),origin),...guardNewV1(root,store)}:undefined;
 return{journal,tools:toolGateV1(root,toolGatePortsV1(root))};
}
