/** 🧫️ A hold file that releases both publication holds, for a fixture checkout whose publication is under test. */
import{mkdirSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{BUILD_HOLDS_PROTOCOL_V1}from"../../🟦️.ts";

export function writeReleasedHoldsV1(root:string,released:readonly string[]|string|null=["g1-server","g1-m01","g1-m12"]):void{
 if(released===null)return;
 const file=join(root,BUILD_HOLDS_PROTOCOL_V1.file);mkdirSync(dirname(file),{recursive:true});
 writeFileSync(file,typeof released==="string"?released:JSON.stringify({version:1,holds:{native:{reason:"grant",released},"self-reinstall":{reason:"grant",released}}}));
}
