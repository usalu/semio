import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
const root="/Users/ueli/Documents/semio",land=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const {landChangesetV1,landOverlayBaseV1,landCacheDirectoryV1,readLandPolicyV1}=await import(join(land,"🟦️.ts"));
const {landBuildOverlayV1,landOverlayRootV1,landRemoveOverlayV1,landCheckedScriptsV1,landTypecheckV1}=await import(join(land,"🔬️gates/🟦️.ts"));
const [stage]=process.argv.slice(2),limits=readLandPolicyV1(),changeset=landChangesetV1(stage,limits);
const hashes=()=>Object.fromEntries(changeset.entries.filter((entry:{base:string|null})=>entry.base!==null).map((entry:{path:string})=>[entry.path,existsSync(join(root,entry.path))?createHash("sha256").update(readFileSync(join(root,entry.path))).digest("hex"):null]));
const before=hashes(),overlay=landOverlayRootV1(landOverlayBaseV1(root,process.env,limits),"h363t");
try{
 await landBuildOverlayV1(root,overlay,changeset,{},limits);
 const scripts=landCheckedScriptsV1(overlay,changeset,landCacheDirectoryV1(root,process.env,limits),limits);
 console.log("scripts",scripts.length);
 const outcome=await landTypecheckV1(overlay,scripts,"en");
 console.log(JSON.stringify(outcome,null,1));
}finally{
 await landRemoveOverlayV1(overlay,{},limits);
 console.log("live bases unchanged:",JSON.stringify(before)===JSON.stringify(hashes()));
}
