import {join} from "node:path";
const root="/Users/ueli/Documents/semio",land=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const {landChangesetV1,landOverlayBaseV1,readLandPolicyV1}=await import(join(land,"🟦️.ts"));
const {landBuildOverlayV1,landOverlayRootV1,landRemoveOverlayV1,landAffectedTestsV1,landDeclaredTestsV1}=await import(join(land,"🔬️gates/🟦️.ts"));
const limits=readLandPolicyV1(),changeset=landChangesetV1(process.argv[2],limits),overlay=landOverlayRootV1(landOverlayBaseV1(root,process.env,limits),"h363a");
try{
 await landBuildOverlayV1(root,overlay,changeset,{},limits);
 const declared=landDeclaredTestsV1(overlay,changeset),affected=await landAffectedTestsV1({overlay,paths:changeset.entries.map((entry:{path:string})=>entry.path)});
 console.log(JSON.stringify({declared,affected},null,1));
}finally{await landRemoveOverlayV1(overlay,{},limits);}
