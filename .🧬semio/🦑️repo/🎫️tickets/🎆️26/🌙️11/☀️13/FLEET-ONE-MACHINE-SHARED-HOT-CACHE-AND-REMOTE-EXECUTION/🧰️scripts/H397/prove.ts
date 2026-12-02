import {createHash} from "node:crypto";
import {existsSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const root="/Users/ueli/Documents/semio",land=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const {landChangesetV1,landOverlayBaseV1,readLandPolicyV1}=await import(join(land,"🟦️.ts"));
const {landBuildOverlayV1,landOverlayRootV1,landRemoveOverlayV1,landTestFilesV1}=await import(join(land,"🔬️gates/🟦️.ts"));
const [stage,...files]=process.argv.slice(2),limits=readLandPolicyV1(),changeset=landChangesetV1(stage,limits);
const hashes=()=>Object.fromEntries(changeset.entries.filter((entry:{base:string|null})=>entry.base!==null).map((entry:{path:string})=>[entry.path,existsSync(join(root,entry.path))?createHash("sha256").update(readFileSync(join(root,entry.path))).digest("hex"):null]));
const before=hashes(),overlay=landOverlayRootV1(landOverlayBaseV1(root,process.env,limits),"h397");
try{
 await landBuildOverlayV1(root,overlay,changeset,{},limits);
 const outcome=await landTestFilesV1({overlay,files,state:join(root,".cache")});
 console.log(JSON.stringify({passed:outcome.passed,lines:outcome.lines,failures:outcome.failures,notVerified:outcome.notVerified,expired:outcome.expired},null,1));
}finally{
 await landRemoveOverlayV1(overlay,{},limits);
 const after=hashes();
 console.log("live bases unchanged:",JSON.stringify(before)===JSON.stringify(after));
}
