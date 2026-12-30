/** 📌 Pin the direct occurrence material delta against R315 postimages. */
import {createHash} from "node:crypto";
import {writeFileSync} from "node:fs";
import {relative} from "node:path";
import sharedPlan from "./ifc4-shared-type-material-plan.json";
import {directOccurrenceMaterialUpdates} from "./ifc4-direct-occurrence-material-ui.ts";
const hash=(v:string|Uint8Array)=>createHash("sha256").update(v).digest("hex"),base=new Map(sharedPlan.map(p=>[p.file,p.after]));
const plan=[...directOccurrenceMaterialUpdates()].flatMap(([file,after])=>{const path=relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before=base.get(path)??(path.endsWith("/occurrence-material-proof.ts")?null:undefined);if(before===undefined)throw Error("occurrence material unknown preimage "+path);const post=hash(after);return before===post?[]:[{file:path,before,after:post,bytes:Buffer.byteLength(after)}]});
writeFileSync(new URL("./ifc4-direct-occurrence-material-plan.json",import.meta.url),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify(plan));
