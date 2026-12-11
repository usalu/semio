import {copyFileSync,constants,existsSync,lstatSync,mkdirSync,readdirSync} from "node:fs";
import {dirname,isAbsolute,join,relative,sep} from "node:path";
import graphSchema from "../../🧬️schema/🔣️.json" with {type:"json"};

const FAULTS=graphSchema.definitions.SnapshotLacksFiles.const.map(fault=>({code:fault.code,pattern:new RegExp(fault.pattern,"u")}));
const SKIPPED=new Set(["target","node_modules",".git"]),MAXIMUM_FILES=5000;

/** 🩹️ The files a refusal says the held snapshot lacks, as workspace-relative paths: one shared classifier for every code the graph schema lists (`SnapshotLacksFiles`), whatever wrapper carried the message; a path outside both the snapshot and the workspace names nothing.
 * @see ../../🧬️schema/🔣️.json */
export function snapshotLackedFilesV1(message:string,roots:{readonly root:string;readonly sourceRoot:string}):string[]{
  const found=new Set<string>();
  for(const fault of FAULTS){
    const hit=fault.pattern.exec(message);
    if(hit?.[1]===undefined)continue;
    const raw=hit[1],local=isAbsolute(raw)?[roots.sourceRoot,roots.root].map(base=>relative(base,raw)).find(path=>!path.startsWith("..")&&!isAbsolute(path)):raw;
    if(local!==undefined&&local!==""&&!local.split(sep).includes("..")&&!local.split("/").includes(".."))found.add(local.split(sep).join("/"));
  }
  return [...found];
}

function copyMissingV1(from:string,to:string,budget:{left:number}):number{
  let copied=0;
  for(const entry of readdirSync(from,{withFileTypes:true})){
    if(budget.left<=0)break;
    const source=join(from,entry.name),target=join(to,entry.name);
    if(entry.isDirectory()){if(!SKIPPED.has(entry.name))copied+=copyMissingV1(source,target,budget);continue;}
    if(!entry.isFile()||existsSync(target))continue;
    mkdirSync(to,{recursive:true});copyFileSync(source,target,constants.COPYFILE_EXCL);budget.left--;copied++;
  }
  return copied;
}

/** 🩹️ Refreshes the files the snapshot lacks from the live tree: the missing file and the files of its directory the snapshot also lacks (a crate a peer added after the cut comes whole, never a manifest alone), each copied only where the snapshot has nothing (never overwritten), bounded; answers the number of files added, zero when the live tree lacks the file too (the refusal then stands).
 * @see ./🧪️tests/🟦️.ts */
export function refreshSnapshotFromLiveV1(roots:{readonly root:string;readonly sourceRoot:string},files:readonly string[]):number{
  let added=0;const budget={left:MAXIMUM_FILES};
  for(const file of files){
    const live=join(roots.root,file),snapshot=join(roots.sourceRoot,file);
    try{
      if(existsSync(snapshot)||!lstatSync(live).isFile())continue;
      added+=copyMissingV1(dirname(live),dirname(snapshot),budget);
    }catch{}
  }
  return added;
}
