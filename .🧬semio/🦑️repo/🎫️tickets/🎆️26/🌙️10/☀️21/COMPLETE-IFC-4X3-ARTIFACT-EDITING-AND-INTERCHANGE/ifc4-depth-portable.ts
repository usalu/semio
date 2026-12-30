import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {resolve} from "node:path";
import {depthTransportUpdates} from "./ifc4-depth-integration-overlay.ts";
import plan from "./ifc4-depth-plan.json";
const hash=(v:string|Uint8Array)=>createHash("sha256").update(v).digest("hex");
/** 🔒 Return the candidate only when its frozen source and output bytes match. */
export function guardedDepthUpdates(){const candidate=depthTransportUpdates(),out=new Map<string,string>();if(candidate.size!==plan.length)throw Error("ifc.depth.plan-size");for(const row of plan){const path=resolve(row.file),before=existsSync(path)?readFileSync(path):null,after=candidate.get(path);if((before===null?null:hash(before))!==row.before||after===undefined||hash(after)!==row.after||Buffer.byteLength(after)!==row.bytes)throw Error("ifc.depth.plan: "+row.file);out.set(path,after)}return out}
