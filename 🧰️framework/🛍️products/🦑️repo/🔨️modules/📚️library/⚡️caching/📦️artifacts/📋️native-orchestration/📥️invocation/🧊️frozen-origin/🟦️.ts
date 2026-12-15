import {readFileSync} from "node:fs";
import {dirname,join,relative,resolve,sep} from "node:path";

/** 🏠️ The original workspace a caller may act in, or `undefined`: a path of the original checkout stays as it is, a path of the caller's own frozen snapshot root maps to the original it copies (the snapshot only mirrors `.cache` as links into the original, so every cache path comes from the real `.cache`). The identity comes from the caller's issued capabilities, never from the environment of the process that checks. */
export function ownedWorkspaceOfV1(authority:Readonly<{root:string;original:string}>,workspace:string):string|undefined{
 const caller=resolve(authority.root),original=resolve(authority.original),candidate=resolve(workspace),within=(base:string):boolean=>candidate===base||candidate.startsWith(base+sep);
 return caller!==original&&within(caller)?original:within(original)?workspace:undefined;
}

/** 🛤️ The path of the original checkout `original` that `path` names when it lies inside a source snapshot lane of that checkout (the sibling `<lane>.receipt.json` names this very folder and `original` as its live root, whichever mode the lane was cut in), or `path` itself. A target declaration baked while a resident graph host stood in another run's lane thus still runs the caller's own source, never the foreign lane that run holds and advances.
 * @see ./🧪️tests/🟦️.ts */
export function laneHeldPathV1(original:string,path:string,read:(file:string)=>string=file=>readFileSync(file,"utf8")):string{
 const live=resolve(original),candidate=resolve(path);
 for(let directory=candidate,depth=0;depth<64&&dirname(directory)!==directory;directory=dirname(directory),depth++){
  if(directory===live)return path;
  try{
   const receipt=JSON.parse(read(directory+".receipt.json")) as {liveRoot?:unknown;snapshotRoot?:unknown};
   if(typeof receipt.liveRoot==="string"&&typeof receipt.snapshotRoot==="string"&&resolve(receipt.liveRoot)===live&&resolve(receipt.snapshotRoot)===directory)return join(live,relative(directory,candidate));
  }catch{}
 }
 return path;
}

export {frozenOriginOfV1,machineRootOfV1,sameCheckoutRootsV1,sameWorkspaceCheckoutV1,workspaceCallerV1} from "./🟨️.mjs";
