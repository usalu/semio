/** 📋 Record exact portable source inputs and outputs for selected-type editing. */
import { createHash } from "node:crypto";
import { existsSync,readFileSync,writeFileSync } from "node:fs";
import { relative,sep } from "node:path";
import { typeLabelIntegrationUpdates } from "./ifc4-type-label-integration.ts";
const hash=(s:string)=>createHash("sha256").update(s).digest("hex");
const plan=[...typeLabelIntegrationUpdates()].map(([path,value])=>({path:relative(process.cwd(),path).split(sep).join("/"),before:existsSync(path)?hash(readFileSync(path,"utf8")):null,after:hash(value),bytes:Buffer.byteLength(value)})).sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
writeFileSync(new URL("./ifc4-type-label-plan.json",import.meta.url),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify({files:plan.length}));
