import {createHash} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,updates} from "./ifc-ordinary-selection-r164-overlay.ts";
const hash=(s:string)=>createHash("sha256").update(s).digest("hex"),before=readFileSync(app,"utf8"),after=updates.get(app)!;
const plan={version:1,file:relative(process.cwd(),app),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after),overlay:hash(readFileSync(resolve(import.meta.dirname,"ifc-ordinary-selection-r164-overlay.ts"),"utf8"))};
writeFileSync(resolve(import.meta.dirname,"ifc-ordinary-selection-r164-plan.json"),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify(plan));
