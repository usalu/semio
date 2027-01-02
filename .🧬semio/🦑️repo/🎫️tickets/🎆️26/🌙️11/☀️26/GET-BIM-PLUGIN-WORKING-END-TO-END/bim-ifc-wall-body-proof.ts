import type { BimCandidateSourceOptionsV1 } from "./bim-candidate-artifacts.ts";
import assert from "node:assert/strict";
import {runBimScopedCandidateProofV1} from "./bim-scoped-candidate-proof.ts";
export const ifcWallBodyScopeFilesV1=Object.freeze(["bim-ifc-wall-body-browser.ts","bim-ifc-wall-body-mounted.ts","bim-ifc-wall-body-model.ts","bim-section-pagination-ifc.ts","bim-mounted-ifc-model.ts"] as const);

/** 🧾 Binds the bilingual wall body scenario to the sealed candidate and source cut. */
export async function ifcWallBodyProofV1(sourcePin:string,candidatePin:string,signal:AbortSignal, options?: BimCandidateSourceOptionsV1) {
  return runBimScopedCandidateProofV1(sourcePin,candidatePin,signal,{
    name:"ifc-wall-body",files:ifcWallBodyScopeFilesV1,
    checkResults(value) {
      assert.ok(Array.isArray(value));assert.deepEqual(value.map(row=>row.language),["en","de"]);
      assert.ok(value.every(row=>row.walls===66&&typeof row.selected==="string"&&row.selected.startsWith("ifc-")),"Incomplete IFC wall body proof");
      return value as Array<{language:"en"|"de";walls:number;selected:string}>;
    },
  }, options);
}
if(import.meta.main) {
  const [source,candidate,...extra]=process.argv.slice(2);assert.ok(source&&candidate&&extra.length===0,"Provide final source and candidate pins");
  const controller=new AbortController(),stop=()=>controller.abort(new Error("Scoped IFC wall body proof interrupted"));
  process.once("SIGINT",stop);process.once("SIGTERM",stop);
  try {console.log(JSON.stringify(await ifcWallBodyProofV1(source,candidate,controller.signal)));}
  finally {process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
