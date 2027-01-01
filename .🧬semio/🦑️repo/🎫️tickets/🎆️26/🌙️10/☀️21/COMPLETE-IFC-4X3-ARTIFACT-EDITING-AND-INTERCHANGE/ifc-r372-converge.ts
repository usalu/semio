/** 🧭 Orders guarded source, build, Pages and physical verification steps. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
type Row={target:string;entry:{before:string;after:string};after:Buffer};
type Steps={owner:()=>Promise<void>;fence:()=>void;read:(path:string)=>string|undefined;install:(row:Row,index:number)=>Promise<void>;normalized:()=>Promise<void>;build:()=>Promise<void>;publish:()=>Promise<void>;physical:()=>Promise<void>};
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
/** 🚦 Converges exact admitted states before the physical browser check. */
export async function convergeR372(rows:Row[],steps:Steps){
 for(const [index,row] of rows.entries()){await steps.owner();steps.fence();const live=steps.read(row.target);assert.ok(live!==undefined);const hash=digest(live);assert.ok(hash===row.entry.before||hash===row.entry.after);if(hash===row.entry.before)await steps.install(row,index);}
 steps.fence();for(const row of rows){const live=steps.read(row.target);assert.ok(live!==undefined);assert.equal(digest(live),row.entry.after);}
 await steps.normalized();await steps.owner();await steps.build();await steps.normalized();await steps.owner();steps.fence();await steps.publish();await steps.normalized();await steps.owner();await steps.physical();await steps.owner();
}
