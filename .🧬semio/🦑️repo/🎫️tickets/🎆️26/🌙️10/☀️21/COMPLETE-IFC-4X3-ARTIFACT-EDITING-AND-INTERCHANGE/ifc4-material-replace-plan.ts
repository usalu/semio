/** 🔒 Record exact current material replacement preimages and postimages. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync,writeFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {materialReplaceUpdates} from "./ifc4-material-replace-portable.ts";
const hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex"),plan=[...materialReplaceUpdates()].map(([file,after])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(after),bytes:Buffer.byteLength(after)}));writeFileSync(resolve(import.meta.dirname,"ifc4-material-replace-plan.json"),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify(plan));
