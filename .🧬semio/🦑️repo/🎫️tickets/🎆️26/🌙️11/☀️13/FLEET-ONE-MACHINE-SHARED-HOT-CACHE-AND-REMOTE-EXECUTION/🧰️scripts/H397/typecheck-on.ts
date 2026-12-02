import {join} from "node:path";
const root="/Users/ueli/Documents/semio",land=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const {landChangesetV1,landCacheDirectoryV1,readLandPolicyV1}=await import(join(land,"🟦️.ts"));
const {landCheckedScriptsV1,landTypecheckV1}=await import(join(land,"🔬️gates/🟦️.ts"));
const [stage,overlay]=process.argv.slice(2),limits=readLandPolicyV1(),changeset=landChangesetV1(stage,limits);
const scripts=landCheckedScriptsV1(overlay,changeset,landCacheDirectoryV1(root,process.env,limits),limits);
console.log("scripts",scripts.length);
const outcome=await landTypecheckV1(overlay,scripts,"en");
console.log(JSON.stringify(outcome,null,1));
