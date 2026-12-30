import {createHash} from "node:crypto";
import {createCasGuardV1} from "../../../../🚦️guard/🟦️.ts";
import {CAS_POLICY_V1} from "../../../../🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../🟦️.ts";
import {createCompressedCasTargetsV1} from "../../🟦️.ts";

/** 🔪️ Stores one compressible object after the other until somebody kills it; says how many ended. */
const [root,seed]=process.argv.slice(2) as [string,string],store=createCasStoreV1({root,guard:createCasGuardV1({root,policy:CAS_POLICY_V1,partition:()=>undefined,usage:async()=>0}),targets:createCompressedCasTargetsV1({root})});
for(let index=0;;index++){
 const content=Buffer.alloc(3000000+index,`${seed} object ${index} _ZN5semio9framework5value17h0123456789abcdefE\0`),hash=createHash("sha256").update(content).digest("hex");
 await store.putChecked((async function*(){for(let at=0;at<content.length;at+=65536)yield content.subarray(at,at+65536);})(),{hash,size:content.length});
 console.log(hash);
}
