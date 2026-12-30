import {createHash} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {updates} from "./ifc-earlier-property-r166-overlay.ts";
const hash=(s:string)=>createHash("sha256").update(s).digest("hex"),changes=[...updates].map(([file,after])=>({file:relative(process.cwd(),file),before:hash(readFileSync(file,"utf8")),after:hash(after),bytes:Buffer.byteLength(after)}));
const plan={version:1,changes,overlay:hash(readFileSync(resolve(import.meta.dirname,"ifc-earlier-property-r166-overlay.ts"),"utf8"))};writeFileSync(resolve(import.meta.dirname,"ifc-earlier-property-r166-plan.json"),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify(plan));
