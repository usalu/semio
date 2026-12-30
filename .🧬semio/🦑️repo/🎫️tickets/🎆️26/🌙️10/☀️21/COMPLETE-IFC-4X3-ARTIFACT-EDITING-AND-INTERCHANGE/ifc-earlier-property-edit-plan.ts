import {writeFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {resolve,sep} from "node:path";
import {plan} from "./ifc-earlier-property-edit-portable.ts";
const output=resolve(process.argv[2]??"");
if(!output.startsWith(resolve(import.meta.dirname,"🗑️generated")+sep))throw Error("plan output must be in ticket generated directory");
const text=JSON.stringify({version:1,scope:"earlier-property-private-label",files:plan},null,2)+"\n";
await writeFile(output,text,{flag:"wx"});
console.log(JSON.stringify({output,sha256:createHash("sha256").update(text).digest("hex"),files:plan.length}));
