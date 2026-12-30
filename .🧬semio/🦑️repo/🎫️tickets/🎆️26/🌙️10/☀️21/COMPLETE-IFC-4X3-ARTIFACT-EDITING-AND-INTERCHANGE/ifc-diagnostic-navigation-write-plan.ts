import {writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {plan} from "./ifc-diagnostic-navigation-portable.ts";
const file=resolve(import.meta.dirname,"🗑️generated/ifc-diagnostic-navigation-r163-v2-plan.json");writeFileSync(file,JSON.stringify({version:1,scope:"ifc-diagnostic-entity-navigation",files:plan},null,2)+"\n",{flag:"wx"});console.log(file,plan.length);
