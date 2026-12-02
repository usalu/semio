import {join} from "node:path";
const root="/Users/ueli/Documents/semio",land=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const {landChangesetV1,landOverlayBaseV1,readLandPolicyV1}=await import(join(land,"🟦️.ts"));
const {landBuildOverlayV1,landOverlayRootV1}=await import(join(land,"🔬️gates/🟦️.ts"));
const [stage]=process.argv.slice(2),limits=readLandPolicyV1(),changeset=landChangesetV1(stage,limits),overlay=landOverlayRootV1(landOverlayBaseV1(root,process.env,limits),"h397keep");
await landBuildOverlayV1(root,overlay,changeset,{},limits);
console.log("OVERLAY="+overlay);
