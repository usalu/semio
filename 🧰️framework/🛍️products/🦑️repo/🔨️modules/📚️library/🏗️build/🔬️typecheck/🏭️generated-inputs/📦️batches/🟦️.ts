import {nxFailureSummaryOfTailV1} from "../../../🔧️tools/🧶️nx/🪵️failure-tail/🟦️.ts";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";

/** 📦️ The owners of one `repo` child and the arguments that ask them: a lone owner is one `repo run <owner>`, several owners are one `repo run-many` whose graph slice, build tool setup and scheduler serve all of them. */
export type ProducerBatchV1=Readonly<{owners:readonly string[];arguments:readonly string[]}>;

/** 🗂️ The target names of each named project's manifest. */
export type ProjectTargetsV1=ReadonlyMap<string,ReadonlySet<string>>;

const split=(owner:string):Readonly<{project:string;target:string}>|undefined=>{
 const at=owner.lastIndexOf(":");
 return at<1||owner.slice(0,at).includes(":")||at===owner.length-1?undefined:{project:owner.slice(0,at),target:owner.slice(at+1)};
};

const single=(owner:string):ProducerBatchV1=>({owners:[owner],arguments:["run",owner]});
const many=(owners:readonly string[]):ProducerBatchV1=>{
 const parts=owners.map(owner=>split(owner)!),names=[...new Set(parts.map(part=>part.target))],projects=[...new Set(parts.map(part=>part.project))];
 return {owners,arguments:["run-many","--targets="+names.join(","),"--projects="+projects.join(",")]};
};

/** 🧮️ Groups the stale owners into as few children as the targets allow: all in one `run-many` when its projects-times-targets product asks exactly these owners (decided from the manifests, so no unasked task of a project joins), else one `run-many` per target name, a lone owner by `repo run`. A project whose manifest is unknown never joins a product. Order of first appearance; the graph orders the tasks inside a child. */
export function planProducerBatchesV1(owners:readonly string[],manifests:ProjectTargetsV1):readonly ProducerBatchV1[]{
 const distinct=[...new Set(owners)],plain=distinct.filter(owner=>split(owner)!==undefined),rest=distinct.filter(owner=>split(owner)===undefined);
 const exact=(group:readonly string[]):boolean=>{
  const parts=group.map(owner=>split(owner)!),asked=new Set(group),projects=[...new Set(parts.map(part=>part.project))],names=[...new Set(parts.map(part=>part.target))];
  return projects.every(project=>{const known=manifests.get(project);return known!==undefined&&names.every(name=>!known.has(name)||asked.has(project+":"+name));});
 };
 const batches:ProducerBatchV1[]=[];
 if(plain.length>1&&exact(plain))batches.push(many(plain));
 else{
  const byName=new Map<string,string[]>();
  for(const owner of plain){const name=split(owner)!.target;byName.set(name,[...byName.get(name)??[],owner]);}
  for(const group of byName.values())batches.push(group.length>1?many(group):single(group[0]!));
 }
 for(const owner of rest)batches.push(single(owner));
 return batches;
}

/** 🔴️ The owners of a batch that the Nx transcript of its `run-many` names as failed or as not run (its own failure summary, the same reading `repo` gives every Nx run; a task is its owner or the owner with a configuration), every owner of the batch when the transcript names none of them. */
export function failedProducerOwnersV1(output:string,owners:readonly string[]):readonly string[]{
 const summary=nxFailureSummaryOfTailV1(output),tasks=[...summary?.failed.map(row=>row.task)??[],...summary?.notRun??[]];
 const named=owners.filter(owner=>tasks.some(task=>task===owner||task.startsWith(owner+":")));
 return named.length?named:owners;
}

/** 📚️ The target names of the manifests of the given projects below the scan roots (the same roots the wasm producers are read from); a project that is not found is left out. */
export function readProjectTargetsV1(root:string,roots:readonly string[],skip:readonly string[],projects:ReadonlySet<string>):ProjectTargetsV1{
 const found=new Map<string,ReadonlySet<string>>();
 const visit=(directory:string):void=>{
  if(found.size===projects.size)return;
  for(const entry of readdirSync(directory,{withFileTypes:true})){
   if(found.size===projects.size)return;
   if(skip.includes(entry.name)||entry.name.startsWith("."))continue;
   const path=join(directory,entry.name);
   if(entry.isDirectory())visit(path);
   else if(entry.isFile()&&entry.name==="📋️project.json"){
    try{const project=JSON.parse(readFileSync(path,"utf8")) as {name?:string;targets?:Readonly<Record<string,unknown>>};if(project.name!==undefined&&projects.has(project.name))found.set(project.name,new Set(Object.keys(project.targets??{})));}catch{}
   }
  }
 };
 for(const scan of roots){const directory=join(root,scan);if(existsSync(directory))visit(directory);}
 return found;
}
