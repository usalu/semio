import {writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {plan} from "./ifc-revolve-portable.ts";
const file=resolve(import.meta.dirname,"🗑️generated/ifc-revolve-r162-v2-plan.json");writeFileSync(file,JSON.stringify({version:1,scope:"ifc4x3-partial-revolve-preview",files:plan},null,2)+"\n",{flag:"wx"});console.log(file,plan.length);
