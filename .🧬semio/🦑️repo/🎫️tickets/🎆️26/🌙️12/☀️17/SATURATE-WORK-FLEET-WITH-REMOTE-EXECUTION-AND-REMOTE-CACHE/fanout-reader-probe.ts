import {validateJsonSchemaSubset} from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import fleet from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
const lines=(await Bun.stdin.text()).trim().split("\n");
for(const l of lines){const m=JSON.parse(l);console.log(m.type,JSON.stringify(validateJsonSchemaSubset((fleet as any).definitions.WorkerReadMessage,m,fleet)).slice(0,600));}
