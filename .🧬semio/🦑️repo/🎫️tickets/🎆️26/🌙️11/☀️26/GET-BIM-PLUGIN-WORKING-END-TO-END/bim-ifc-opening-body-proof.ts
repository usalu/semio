import type { BimCandidateSourceOptionsV1 } from "./bim-candidate-artifacts.ts";
import assert from "node:assert/strict";
import {runBimScopedCandidateProofV1} from "./bim-scoped-candidate-proof.ts";
export const ifcOpeningBodyScopeFilesV1=Object.freeze(["bim-ifc-opening-body-browser.ts","bim-ifc-opening-body-mounted.ts","bim-ifc-opening-body-model.ts","bim-ifc-opening-body-fixture.ts","bim-mounted-ifc-model.ts"] as const);

/** 🧾 Binds the bilingual IFC opening import scenario to the sealed candidate and source cut. */
export async function ifcOpeningBodyProofV1(sourcePin:string,candidatePin:string,signal:AbortSignal, options?: BimCandidateSourceOptionsV1) {
  return runBimScopedCandidateProofV1(sourcePin,candidatePin,signal,{
    name:"ifc-opening-body",files:ifcOpeningBodyScopeFilesV1,
    checkResults(value) {
      assert.ok(Array.isArray(value));assert.deepEqual(value.map(row=>row.language),["en","de"]);
      assert.ok(value.every(row=>row.openings===1&&row.id==="ifc-0000000000000000000300"&&typeof row.offset==="number"&&Math.abs(row.offset-.45)<1e-6),"Incomplete IFC opening body proof");
      return value as Array<{language:"en"|"de";openings:number;id:string;offset:number}>;
    },
  }, options);
}
if(import.meta.main) {
  const [source,candidate,...extra]=process.argv.slice(2);assert.ok(source&&candidate&&extra.length===0,"Provide final source and candidate pins");
  const controller=new AbortController(),stop=()=>controller.abort(new Error("Scoped IFC opening body proof interrupted"));
  process.once("SIGINT",stop);process.once("SIGTERM",stop);
  try {console.log(JSON.stringify(await ifcOpeningBodyProofV1(source,candidate,controller.signal)));}
  finally {process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
