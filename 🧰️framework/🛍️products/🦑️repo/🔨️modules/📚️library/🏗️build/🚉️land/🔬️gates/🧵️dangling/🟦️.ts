/** 🧵️ Tells apart the dangling imports a stage causes from those the live tree already has.
 * @see ../🟦️.ts `landRunGatesV1` */
import {posix} from "node:path";

/** 🧶️ One import that resolves to nothing: a `module`, a `json-file` (`path` is the missing file) or a `json-key` (`path` is the key the document lacks). */
export type LandDanglingV1=Readonly<{kind:"module"|"json-file"|"json-key";file:string;specifier:string;path?:string}>;

const stemV1=(path:string):string=>path.replace(/(?:\.d\.[mc]?ts|\.[mc]?[jt]sx?)$/u,"");

/** 🎭️ Whether the stage touches the importer, or writes, deletes or moves what it imports. */
export function landDanglingStagedV1(row:LandDanglingV1,staged:readonly string[]):boolean{
 const specified=posix.join(posix.dirname(row.file),row.specifier.split(/[?#]/u,1)[0]!),targets=[specified,...row.kind==="json-file"&&row.path!==undefined?[row.path]:[]];
 return staged.some(path=>path===row.file||targets.some(target=>path===target||path===target+".json"||path.startsWith(target+"/")||stemV1(path)===stemV1(target)));
}

/** ⚖️ Splits the dangling imports of the overlay: an untouched one (see `landDanglingStagedV1`) that `live` reports for the same importer, specifier and path is `liveRed`, every other one `caused`; a fault of `live` counts as caused. */
export function landDanglingSplitV1<Row extends LandDanglingV1>(rows:readonly Row[],staged:readonly string[],live:(kind:Row["kind"],file:string)=>readonly Readonly<{specifier:string;path?:string}>[]):Readonly<{caused:readonly Row[];liveRed:readonly Row[]}>{
 const caused:Row[]=[],liveRed:Row[]=[];
 for(const row of rows){
  let same=false;
  if(!landDanglingStagedV1(row,staged))try{same=live(row.kind,row.file).some(found=>found.specifier===row.specifier&&(row.kind==="module"||found.path===row.path));}catch{}
  (same?liveRed:caused).push(row);
 }
 return Object.freeze({caused:Object.freeze(caused),liveRed:Object.freeze(liveRed)});
}
