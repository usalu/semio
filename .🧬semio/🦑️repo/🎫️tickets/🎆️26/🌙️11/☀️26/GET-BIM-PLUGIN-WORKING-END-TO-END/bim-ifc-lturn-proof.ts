import type { BimCandidateSourceOptionsV1 } from "./bim-candidate-artifacts.ts";
import assert from "node:assert/strict";
import {runBimScopedCandidateProofV1} from "./bim-scoped-candidate-proof.ts";
import spec from "./bim-ifc-lturn-spec.ts";
export const ifcLturnScopeFilesV1=Object.freeze(["bim-ifc-lturn-browser.ts","bim-ifc-lturn-model.ts","bim-ifc-lturn-fixtures.ts","bim-ifc-lturn-spec.ts","bim-mounted-ifc-model.ts"] as const);
/** 🧪 Admits only complete bilingual evidence for both unit systems. */
export function checkIfcLturnResultsV1(value:unknown){
 assert.ok(Array.isArray(value));assert.deepEqual(value.map(row=>[row.language,row.unit]),[["en","m"],["en","mm"],["de","m"],["de","mm"]]);
 assert.ok(value.every(row=>row.stairs===1&&row.id===spec.stairId),"Incomplete IFC LTurn evidence");
 return value as Array<{language:"en"|"de";unit:"m"|"mm";stairs:number;id:string}>;
}
/** 🧾 Binds bilingual metre and millimetre staircase imports to one sealed candidate. */
export async function ifcLturnProofV1(sourcePin:string,candidatePin:string,signal:AbortSignal, options?: BimCandidateSourceOptionsV1){
 return runBimScopedCandidateProofV1(sourcePin,candidatePin,signal,{name:"ifc-lturn",files:ifcLturnScopeFilesV1,checkResults:checkIfcLturnResultsV1}, options);
}
if(import.meta.main){
 const [source,candidate,...extra]=process.argv.slice(2);assert.ok(source&&candidate&&extra.length===0,"Provide final source and candidate pins");
 const controller=new AbortController(),stop=()=>controller.abort(new Error("Scoped LTurn proof interrupted"));
 process.once("SIGINT",stop);process.once("SIGTERM",stop);
 try{console.log(JSON.stringify(await ifcLturnProofV1(source,candidate,controller.signal)));}
 finally{process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
