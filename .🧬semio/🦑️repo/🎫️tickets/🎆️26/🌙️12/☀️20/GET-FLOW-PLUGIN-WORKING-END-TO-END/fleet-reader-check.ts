/** 🩺️ Validates the frames of the native worker reader (on stdin) against the schema that `repo fleet run` applies and prints each rejection. */
import fleet from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import * as ready from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
const receipt=ready.namedWorkerReceiptV1(process.argv[2]!);
for(const line of (await Bun.stdin.text()).split("\n").filter(Boolean)){
 const frame=JSON.parse(line),errors=validateJsonSchemaSubset((fleet as any).definitions.WorkerReadMessage,frame,fleet as any);
 console.log(frame.type,"schema",JSON.stringify(errors).slice(0,1500),"order",errors.length?"-":receipt.accept(frame));
}
