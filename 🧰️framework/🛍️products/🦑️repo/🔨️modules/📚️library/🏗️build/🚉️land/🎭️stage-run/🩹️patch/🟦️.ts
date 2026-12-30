import {closeSync,fstatSync,lstatSync,openSync,readSync,realpathSync} from "node:fs";
import {isAbsolute,join,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {applyToolingPatchImagesV1} from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts";
import {landAreaOfV1,landHashV1,landPathV1,type LandChangesetV1,type LandPolicyV1} from "../../🟦️.ts";
import {refuseStageRunV1} from "../📖️texts/🟦️.ts";
import {refuseLandV1} from "../../📖️texts/🟦️.ts";
import {damagedNameV1,escapedNameV1} from "../../../../../🤝️shared-worktree/🚧️boundary/🧨️damaged-name/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

type FileRow=Readonly<{path:string;pre:string;post:string}>;
type InputRow=Readonly<{path:string;sha256:string}>;
type Descriptor=Readonly<{version:1;lane:string;patch:string;patchSha256:string;files:readonly FileRow[];inputs?:readonly InputRow[]}>;
const maximum=16*1024*1024;

/** 🛡️ Reads a bounded regular file with stable physical identity. */
function stableFileV1(path:string,limit:number,unique=false):Buffer {
 const before=lstatSync(path);if(!before.isFile()||before.isSymbolicLink()||before.size>limit||unique&&before.nlink!==1)throw Error("bounded regular file required");
 const fd=openSync(path,"r");try {
  const start=fstatSync(fd);if(start.dev!==before.dev||start.ino!==before.ino||start.size!==before.size)throw Error("file identity changed");
  const bytes=Buffer.alloc(start.size);let at=0;while(at<bytes.length){const count=readSync(fd,bytes,at,bytes.length-at,at);if(!count)throw Error("incomplete file");at+=count;}
  const end=fstatSync(fd),named=lstatSync(path);if(end.dev!==start.dev||end.ino!==start.ino||end.size!==start.size||end.mtimeMs!==start.mtimeMs||named.dev!==start.dev||named.ino!==start.ino||unique&&(end.nlink!==1||named.nlink!==1))throw Error("file changed");return bytes;
 } finally {closeSync(fd);}
}

/** 🧭️ Refuses source paths that escape or traverse links. */
export function patchStageSourcePathV1(root:string,path:string,policy:LandPolicyV1):string {
 if(isAbsolute(path)||path.includes("\\")||path.includes(":")||path.split("/").some(part=>!part||part==="."||part==="..")||!path.startsWith("✏️s/")||landPathV1(root,root,path,policy)!==path)throw Error("owned relative source path required");
 let current=realpathSync(root);for(const part of path.split("/")){current=join(current,part);if(lstatSync(current).isSymbolicLink())throw Error("source links refused");}
 return current;
}

/** 🧾️ Reads exact bounded patch input into an ordinary in-memory land changeset. */
export function readPatchStageV1(root:string,directory:string,policy:LandPolicyV1):Readonly<{changeset:LandChangesetV1;digest:string;verify:()=>void;inputPaths:readonly string[];verifyInputs:(root:string)=>void}> {
 const descriptorBytes=stableFileV1(join(directory,"patch-stage.json"),maximum),document=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(descriptorBytes));
 if(validateJsonSchemaSubset(schema as never,document,schema as never).length)throw Error("invalid patch stage descriptor");
 const desc=document as Descriptor,patchBytes=stableFileV1(join(directory,desc.patch),maximum);
 if(landHashV1(patchBytes)!==desc.patchSha256)throw Error("patch digest changed");
 const patch=new TextDecoder("utf-8",{fatal:true}).decode(patchBytes),source=new Map<string,Uint8Array>(),rows=new Map<string,FileRow>();let total=0;
 const lines=patch.split("\n"),sections=new Set<string>();
 for(let i=0;i<lines.length;i++)if(lines[i]!.startsWith("diff --git ")){
  const match=lines[i]!.match(/^diff --git a\/(\S+) b\/(\S+)$/u),path=match?.[1];
  if(!path||path!==match?.[2]||sections.has(path)||lines[i+1]!=="--- a/"+path||lines[i+2]!=="+++ b/"+path)throw Error("patch section headers changed");sections.add(path);
 }
 if(sections.size!==desc.files.length||desc.files.some(row=>!sections.has(row.path))||desc.files.length>policy.limits.maximumEntries)throw Error("patch file set changed");
 for(const row of desc.files){
  if(damagedNameV1(row.path))throw refuseLandV1("invalid","path.damaged",{path:escapedNameV1(row.path)});
  if(rows.has(row.path))throw Error("duplicate source path");const bytes=stableFileV1(patchStageSourcePathV1(root,row.path,policy),maximum);total+=bytes.length;
  if(total>maximum||landHashV1(bytes)!==row.pre)throw Error("source preimage changed");rows.set(row.path,row);source.set(row.path,bytes);
 }
 const inputs=desc.inputs??[],seen=new Set(rows.keys()),physical=new Set<string>();
 const identity=(file:string)=>{const stat=lstatSync(file);return `${stat.dev}:${stat.ino}`;};
 if(rows.size+inputs.length>policy.limits.maximumEntries)throw Error("patch input count exceeded");
 for(const row of desc.files)physical.add(identity(patchStageSourcePathV1(root,row.path,policy)));
 for(const row of inputs){
  if(seen.has(row.path))throw Error("duplicate or overlapping input path");seen.add(row.path);
  const file=patchStageSourcePathV1(root,row.path,policy),bytes=stableFileV1(file,maximum,true),key=identity(file);total+=bytes.length;
  if(physical.has(key))throw Error("duplicate or overlapping input identity");physical.add(key);
  if(total>maximum)throw Error("patch input byte limit exceeded");
  if(landHashV1(bytes)!==row.sha256)throw refuseStageRunV1("stale","stage.pinned-input-changed",{path:row.path});
 }
 const output=applyToolingPatchImagesV1(source,patch);if(output.size!==rows.size||[...output.values()].reduce((sum,bytes)=>sum+bytes.byteLength,0)>policy.limits.maximumBytes)throw Error("patch file set or size changed");
 const bases:Record<string,string>={},entries=[];
 for(const [path,bytes] of output){const row=rows.get(path);if(!row||landHashV1(bytes)!==row.post)throw Error("patch postimage changed");bases[path]=row.pre;entries.push({path,op:"write" as const,base:row.pre,after:row.post,area:landAreaOfV1(path,policy).area});}
 entries.sort((a,b)=>a.path.localeCompare(b.path));
 const stage={version:1 as const,id:"patch",lane:desc.lane,title:"patch",bases,deletes:[]};
 const verifyInputs=(sourceRoot:string)=>{
  if(!inputs.length)return;
  const held=new Set(desc.files.map(row=>identity(patchStageSourcePathV1(sourceRoot,row.path,policy))));
  for(const row of inputs){const file=patchStageSourcePathV1(sourceRoot,row.path,policy),bytes=stableFileV1(file,maximum,true),key=identity(file);if(held.has(key))throw Error("duplicate or overlapping input identity");held.add(key);if(landHashV1(bytes)!==row.sha256)throw refuseStageRunV1("stale","stage.pinned-input-changed",{path:row.path});}
 };
 const verify=()=>{for(const row of desc.files)if(landHashV1(stableFileV1(patchStageSourcePathV1(root,row.path,policy),maximum))!==row.pre)throw Error("source preimage changed");verifyInputs(root);};
 return {changeset:{stage,entries,bytes:output},digest:landHashV1(descriptorBytes),verify,inputPaths:inputs.map(row=>row.path),verifyInputs};
}
