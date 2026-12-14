import {resolve} from "node:path";
const root=process.cwd();
const land=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts"));
const patch=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts"));
const stage=patch.readPatchStageV1(root,resolve(import.meta.dir,"🗑️generated/tv"),land.readLandPolicyV1());
stage.verify();stage.verifyInputs(root);console.log(JSON.stringify({digest:stage.digest,files:stage.changeset.bytes.size,verified:true}));
