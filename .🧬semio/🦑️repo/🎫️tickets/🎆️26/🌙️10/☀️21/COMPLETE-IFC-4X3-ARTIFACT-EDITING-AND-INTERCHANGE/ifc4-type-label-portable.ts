/** 🪟 Guard the selected-type authoring source map. */
import { createHash } from "node:crypto";
import { existsSync,readFileSync } from "node:fs";
import { relative,resolve,sep } from "node:path";
import { typeLabelIntegrationUpdates } from "./ifc4-type-label-integration.ts";
import plan from "./ifc4-type-label-plan.json";
const hash=(s:string)=>createHash("sha256").update(s).digest("hex");
export function typeLabelRelease(){const updates=typeLabelIntegrationUpdates(),result=new Map<string,string>();if(updates.size!==plan.length)throw Error("type-label plan scope");for(const item of plan){const path=resolve(item.path),before=existsSync(path)?hash(readFileSync(path,"utf8")):null,value=updates.get(path);if(before!==item.before||value===undefined||hash(value)!==item.after||Buffer.byteLength(value)!==item.bytes||relative(process.cwd(),path).split(sep).join("/")!==item.path||result.has(item.path))throw Error(`type-label plan mismatch: ${item.path}`);result.set(item.path,value)}return result}
