import {readdirSync} from "node:fs";
import {join} from "node:path";
import {partitionEntryKeysV1} from "../📍️establish/🟦️.ts";
import {readSealedPointerV1,readSealedReceiptV1,sealedDriftSessionV1,sealedEntryOfV1,sealedExactSourceV1,sealedPolicyV1,type SealedDriftSessionV1,type SealedPointerV1,type SealedPolicyV1} from "../🟦️.ts";
import {partitionGroupV1,partitionPublishedV1} from "../🔀️partition/📌️retention/🟦️.ts";

export type SealedLiveExactEntriesV1=Readonly<{door:string;kernels:readonly string[]}>;
/** 🪞️ Why a sealed implementation is not proven to be the live tree: an entry has no pointer (`pointer`), its snapshot is not an exact capture of the live files (`source`), a file moved between the two looks of the proof (`changed`), the runner could not run the proof at all (`unavailable`), or the group of the pointers is not the published one a front door runs (`unpublished`). */
export type SealedLiveExactV1=Readonly<{exact:true}>|Readonly<{exact:false;reason:"pointer"|"source"|"changed"|"unpublished"|"unavailable";detail:string}>;
export type SealedLiveExactInputV1=Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;policy?:SealedPolicyV1;entries?:SealedLiveExactEntriesV1;step?:(name:string)=>void}>;

type Look=Readonly<{session:SealedDriftSessionV1;pointers:readonly SealedPointerV1[]}>|Extract<SealedLiveExactV1,{exact:false}>;

const stamp=(row:ReturnType<SealedDriftSessionV1["stats"]["get"]>):string=>row===undefined||!row.isFile()?"":[row.dev,row.ino,row.size,row.nlink,row.mtimeNs,row.ctimeNs].join(":");

/** 🔠️ The first of `paths` (relative to `root`) whose name, or the name of one of its folders, is no longer spelled so in its listing: a case-only rename leaves every `stat` of the old spelling succeeding where the file system ignores case. */
function respelledV1(root:string,paths:Iterable<string>):string|undefined{
 const listings=new Map<string,Set<string>>(),spelled=new Set<string>([""]);
 const holds=(folder:string,name:string):boolean=>{
  let names=listings.get(folder);
  if(names===undefined){names=new Set(readdirSync(join(root,folder)));listings.set(folder,names);}
  return names.has(name)||[...names].some(found=>found.normalize("NFC")===name.normalize("NFC"));
 };
 const check=(path:string):boolean=>{
  if(spelled.has(path))return true;
  const cut=path.lastIndexOf("/"),folder=cut<0?"":path.slice(0,cut);
  if(!check(folder)||!holds(folder,path.slice(cut+1)))return false;
  spelled.add(path);return true;
 };
 for(const path of paths)try{if(!check(path))return path;}catch{return path;}
 return undefined;
}

/** 🪞️ Proves, reading only, that what a front door would run now is the live tree: the door and every kernel have a current pointer whose receipt is an exact capture that still matches the live files (`sealedExactSourceV1`), and those pointers are the published group. Every captured file must still be spelled as captured. Every entry is looked at twice and a file whose stamp differs between the looks refuses, so a proven answer names one instant (between the looks) at which all entries matched the tree together: a file changed while the proof runs is never accepted as part of a mixed tree. Capturing and promoting nothing.
 * @see ./🧪️vectors.json
 * @see ./🐍️.py */
export function sealedLiveExactV1(input:SealedLiveExactInputV1):SealedLiveExactV1{
 const policy=input.policy??sealedPolicyV1,{door,kernels}=input.entries??partitionEntryKeysV1(),step=input.step??(()=>{});
 const look=(name:string):Look=>{
  const session=sealedDriftSessionV1(),pointers:SealedPointerV1[]=[],files=new Set<string>();
  for(const entry of[door,...kernels]){
   const store=sealedEntryOfV1(input.root,entry,policy),pointer=readSealedPointerV1(store);
   if(pointer===undefined)return{exact:false,reason:"pointer",detail:entry};
   const receipt=readSealedReceiptV1(store,pointer.digest);
   if(!sealedExactSourceV1(input.root,receipt,policy,input.environment,session))return{exact:false,reason:"source",detail:entry};
   for(const[path] of receipt!.tree!.files)files.add(path);
   pointers.push(pointer);step(`${name}:${entry}`);
  }
  const respelled=name==="first"?respelledV1(input.root,files):undefined;
  return respelled===undefined?{session,pointers}:{exact:false,reason:"source",detail:respelled};
 };
 const first=look("first");
 if("exact" in first)return first;
 step("between");
 const second=look("second");
 if("exact" in second)return second;
 for(const[index,pointer] of first.pointers.entries())if(second.pointers[index]!.digest!==pointer.digest)return{exact:false,reason:"changed",detail:pointer.entry};
 for(const[path,row] of first.session.stats)if(stamp(row)!==stamp(second.session.stats.get(path)))return{exact:false,reason:"changed",detail:path};
 if(!partitionPublishedV1(input.root,partitionGroupV1(second.pointers[0]!,second.pointers.slice(1)),policy))return{exact:false,reason:"unpublished",detail:door};
 return{exact:true};
}
