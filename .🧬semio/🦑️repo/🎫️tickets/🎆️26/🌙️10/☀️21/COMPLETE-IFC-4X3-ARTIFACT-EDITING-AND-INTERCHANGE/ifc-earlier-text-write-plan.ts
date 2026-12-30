import {writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {plan} from "./ifc-earlier-text-portable.ts";
const file=resolve(import.meta.dirname,"🗑️generated/ifc-earlier-text-r161-plan.json");writeFileSync(file,JSON.stringify({version:1,scope:"earlier-property-private-text",files:plan},null,2)+"\n",{flag:"wx"});console.log(file,plan.length);
