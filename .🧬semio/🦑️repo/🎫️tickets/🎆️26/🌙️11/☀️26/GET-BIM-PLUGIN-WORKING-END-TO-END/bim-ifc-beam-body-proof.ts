import type { BimCandidateSourceOptionsV1 } from "./bim-candidate-artifacts.ts";
import assert from "node:assert/strict";
import {runBimScopedCandidateProofV1} from "./bim-scoped-candidate-proof.ts";
export const ifcBeamBodyScopeFilesV1=Object.freeze(["bim-ifc-beam-body-browser.ts","bim-ifc-beam-body-mounted.ts","bim-ifc-beam-body-model.ts","bim-ifc-beam-body-fixture.ts","bim-mounted-ifc-model.ts"] as const);

/** 🧾 Binds the bilingual IFC beam import scenario to the sealed candidate and source cut. */
export async function ifcBeamBodyProofV1(sourcePin:string,candidatePin:string,signal:AbortSignal, options?: BimCandidateSourceOptionsV1) {
  return runBimScopedCandidateProofV1(sourcePin,candidatePin,signal,{
    name:"ifc-beam-body",files:ifcBeamBodyScopeFilesV1,
    checkResults(value) {
      assert.ok(Array.isArray(value));assert.deepEqual(value.map(row=>row.language),["en","de"]);
      assert.ok(value.every(row=>row.beams===1&&row.id==="ifc-0000000000000000000012"),"Incomplete IFC beam body proof");
      return value as Array<{language:"en"|"de";beams:number;id:string}>;
    },
  }, options);
}
if(import.meta.main) {
  const [source,candidate,...extra]=process.argv.slice(2);assert.ok(source&&candidate&&extra.length===0,"Provide final source and candidate pins");
  const controller=new AbortController(),stop=()=>controller.abort(new Error("Scoped IFC beam body proof interrupted"));
  process.once("SIGINT",stop);process.once("SIGTERM",stop);
  try {console.log(JSON.stringify(await ifcBeamBodyProofV1(source,candidate,controller.signal)));}
  finally {process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
