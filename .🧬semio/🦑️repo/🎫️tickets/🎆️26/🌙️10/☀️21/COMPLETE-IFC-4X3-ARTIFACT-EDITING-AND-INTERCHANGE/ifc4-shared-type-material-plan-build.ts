/** 📌 Pin the read-only shared-material delta against the R313 postimages. */
import {createHash} from "node:crypto";
import {writeFileSync} from "node:fs";
import {relative} from "node:path";
import inheritedPlan from "./ifc4-inherited-material-plan.json";
import {sharedMaterialUpdates} from "./ifc4-shared-type-material-ui.ts";
const hash=(v:string|Uint8Array)=>createHash("sha256").update(v).digest("hex"),base=new Map(inheritedPlan.map(p=>[p.file,p.after]));
const plan=[...sharedMaterialUpdates()].map(([file,after])=>{const path=relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before=base.get(path)??(path.endsWith("/type-material-proof.ts")?"03c48a31b5c9a8e714ad2591870a8cc220533b1ea7c378a8c277742a324a4cbd":undefined);if(!before)throw Error("shared material unknown preimage "+path);return{file:path,before,after:hash(after),bytes:Buffer.byteLength(after)}});
writeFileSync(new URL("./ifc4-shared-type-material-plan.json",import.meta.url),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify(plan));
