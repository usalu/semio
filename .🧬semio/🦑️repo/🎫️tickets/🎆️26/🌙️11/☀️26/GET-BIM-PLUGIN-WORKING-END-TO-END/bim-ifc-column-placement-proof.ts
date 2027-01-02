import type { BimCandidateSourceOptionsV1 } from "./bim-candidate-artifacts.ts";
import assert from "node:assert/strict";
import {runBimScopedCandidateProofV1} from "./bim-scoped-candidate-proof.ts";
export const ifcColumnPlacementScopeFilesV1=Object.freeze([
  "bim-ifc-column-placement-browser.ts","bim-ifc-column-placement-mounted.ts",
  "bim-ifc-column-placement-fixture.ts","bim-ifc-column-placement-model.ts","bim-mounted-ifc-model.ts",
] as const);
/** 🧾 Checks the exact untagged-column import against a sealed candidate in both locales. */
export async function ifcColumnPlacementProofV1(sourcePin:string,candidatePin:string,signal:AbortSignal, options?: BimCandidateSourceOptionsV1) {
  return runBimScopedCandidateProofV1(sourcePin,candidatePin,signal,{
    name:"ifc-column-placement",files:ifcColumnPlacementScopeFilesV1,
    checkResults(value) {
      assert.ok(Array.isArray(value),"Expected scoped IFC placement results");
      assert.deepEqual(value.map(row=>row.language),["en","de"]);
      assert.ok(value.every(row=>row.columns===4&&row.skipped===2),"Incomplete IFC placement result");
      return value as Array<{language:"en"|"de";columns:number;skipped:number}>;
    },
  }, options);
}
if(import.meta.main) {
  const [source,candidate,...extra]=process.argv.slice(2);
  assert.ok(source&&candidate&&extra.length===0,"Provide final source and compact candidate SHA-256 pins");
  const controller=new AbortController(),stop=()=>controller.abort(new Error("IFC column placement proof interrupted"));
  process.once("SIGINT",stop);process.once("SIGTERM",stop);
  try { console.log(JSON.stringify(await ifcColumnPlacementProofV1(source,candidate,controller.signal))); }
  finally {process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
