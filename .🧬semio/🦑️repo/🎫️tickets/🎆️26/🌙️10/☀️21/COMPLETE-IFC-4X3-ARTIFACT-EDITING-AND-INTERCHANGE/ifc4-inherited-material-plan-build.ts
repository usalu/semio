/** 📌 Capture exact current preimages for the ticket-only type material candidate. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync,writeFileSync} from "node:fs";
import {relative} from "node:path";
import {inheritedMaterialUpdates} from "./ifc4-inherited-material-ui.ts";
const hash=(v:string|Uint8Array)=>createHash("sha256").update(v).digest("hex");
const plan=[...inheritedMaterialUpdates()].map(([file,after])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(after),bytes:Buffer.byteLength(after)}));
writeFileSync(new URL("./ifc4-inherited-material-plan.json",import.meta.url),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify(plan));
