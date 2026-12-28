import {createHash} from "node:crypto";
import {constants,copyFileSync,lstatSync,mkdirSync,readdirSync,readlinkSync,realpathSync,rmSync,symlinkSync,utimesSync,type Stats} from "node:fs";
import {dirname,join} from "node:path";
import {landLiveBytesV1} from "../../📖️live-read/🟦️.ts";
import {stageBreatheV1,stageSyncTreeV1,type StageSyncPaceV1} from "../🔁️change-sync/🟦️.ts";

/** 🧽️ What judges a path of an overlay against the live checkout `root`: `linked` names the folders of the real folders that are links to the live ones, `real` whether a top folder is one of them, `mirrored` whether a top folder holds every member of the live one, `skipped` the paths that are not compared (staged, left out). */
export type StageResidueV1=Readonly<{root:string;overlay:string;linked:(relative:string)=>boolean;real:(top:string)=>boolean;mirrored:(top:string)=>boolean;skipped:(path:string)=>boolean;omitted:(path:string)=>boolean;pace:StageSyncPaceV1;fail:()=>Error;signal?:AbortSignal}>;

const probe=(path:string):Stats|undefined=>{try{return lstatSync(path);}catch{return undefined;}};
const belowLink=(overlay:string,parts:readonly string[]):boolean=>parts.slice(0,-1).some((_,index)=>probe(join(overlay,...parts.slice(0,index+1)))?.isSymbolicLink()===true);
const bound=(parts:readonly string[]):boolean=>parts.includes("node_modules");

/** ♻️ Takes every written path `paths` of an overlay back to the live state: what lies below a link is left alone, a folder the live tree lacks goes whole, a file or link is removed and copied again from the live tree (so a restored modification time does not hide a change), and a written folder of a mirrored top gets the missing and loses the extra members. */
export async function stageRestoreV1(judge:StageResidueV1,paths:readonly string[]):Promise<void>{
 const {root,overlay}=judge;
 for(const path of [...new Set(paths)].sort()){
  if(judge.signal?.aborted)throw judge.fail();
  await stageBreatheV1(judge.pace,"files");
  const parts=path.split("/");
  if(belowLink(overlay,parts)||judge.omitted(path))continue;
  const lacking=parts.findIndex((_,index)=>probe(join(root,...parts.slice(0,index+1)))===undefined);
  if(lacking>=0){rmSync(join(overlay,...parts.slice(0,lacking+1)),{recursive:true,force:true});continue;}
  const from=join(root,path),to=join(overlay,path),live=probe(from)!,held=probe(to),top=parts[0]!;
  if(live.isDirectory()){
   if(held!==undefined&&!held.isDirectory())rmSync(to,{force:true});
   if(judge.mirrored(top))await stageSyncTreeV1(from,to,path,judge.real(top)?judge.linked:()=>false,judge.fail,judge.signal,false,{pace:judge.pace,omitted:judge.omitted});
   continue;
  }
  rmSync(to,{recursive:true,force:true});mkdirSync(dirname(to),{recursive:true});
  if(live.isSymbolicLink())symlinkSync(readlinkSync(from),to);
  else{copyFileSync(from,to,constants.COPYFILE_FICLONE);utimesSync(to,live.atime,live.mtime);}
 }
}

const digest=(path:string):string=>createHash("sha256").update(landLiveBytesV1(path)).digest("hex");

/** ⚖️ The paths of `paths` whose overlay state differs from the live one (absence, SHA-256 of the content, link target, member names of a mirrored folder; outside the mirrored folders a link to the live file itself is its live state); a path below a link, a bound `node_modules` and a path the live tree changed after `since` are not judged. */
export async function stageProofV1(judge:StageResidueV1,paths:readonly string[],since:number):Promise<readonly string[]>{
 const {root,overlay}=judge,differing:string[]=[];
 for(const path of [...new Set(paths)].sort()){
  if(judge.signal?.aborted)throw judge.fail();
  await stageBreatheV1(judge.pace,"files");
  const parts=path.split("/"),top=parts[0]!;
  if(bound(parts)||judge.omitted(path)||judge.skipped(path)||belowLink(overlay,parts))continue;
  const live=probe(join(root,path)),held=probe(join(overlay,path));
  if(live!==undefined&&live.ctimeMs>=since)continue;
  let same:boolean;
  if(live===undefined)same=held===undefined;
  else if(held===undefined)same=!judge.mirrored(top);
  else if(live.isSymbolicLink())same=held.isSymbolicLink()&&readlinkSync(join(overlay,path))===readlinkSync(join(root,path));
  else if(live.isDirectory()){
   if(held.isSymbolicLink())same=readlinkSync(join(overlay,path))===realpathSync(join(root,path));
   else if(!held.isDirectory())same=false;
   else if(!judge.mirrored(top))same=true;
   else{const names=new Set(readdirSync(join(root,path)));same=[...names].every(name=>probe(join(overlay,path,name))!==undefined)&&readdirSync(join(overlay,path)).every(name=>names.has(name)||name==="node_modules"||judge.skipped(path+"/"+name));}
  }else if(held.isSymbolicLink()&&!judge.mirrored(top))same=readlinkSync(join(overlay,path))===join(root,path);
  else same=held.isFile()&&held.size===live.size&&digest(join(overlay,path))===digest(join(root,path));
  if(!same)differing.push(path);
 }
 return differing;
}
