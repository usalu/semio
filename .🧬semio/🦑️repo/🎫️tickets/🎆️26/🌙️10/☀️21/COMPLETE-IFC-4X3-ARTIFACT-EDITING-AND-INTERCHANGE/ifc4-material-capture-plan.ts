/** 🔒 Record the current virtual source preimages and postimages. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync,writeFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {materialCaptureUpdates} from "./ifc4-material-capture-ui.ts";
const hash=(v:string|Uint8Array)=>createHash("sha256").update(v).digest("hex"),plan=[...materialCaptureUpdates()].map(([file,after])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(after),bytes:Buffer.byteLength(after)}));writeFileSync(resolve(import.meta.dirname,"ifc4-material-capture-plan.json"),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify(plan));
