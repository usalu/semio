import {createHash} from "node:crypto";
import {existsSync,readFileSync,writeFileSync} from "node:fs";
import {relative,resolve,sep} from "node:path";
import {depthTransportUpdates} from "./ifc4-depth-integration-overlay.ts";
const hash=(v:string|Uint8Array)=>createHash("sha256").update(v).digest("hex"),updates=depthTransportUpdates(),rows=[...updates].map(([file,text])=>({file:relative(process.cwd(),file).split(sep).join("/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(text),bytes:Buffer.byteLength(text)})).sort((a,b)=>a.file.localeCompare(b.file));writeFileSync(resolve(import.meta.dirname,"ifc4-depth-plan.json"),JSON.stringify(rows,null,2)+"\n");console.log(JSON.stringify(rows));
