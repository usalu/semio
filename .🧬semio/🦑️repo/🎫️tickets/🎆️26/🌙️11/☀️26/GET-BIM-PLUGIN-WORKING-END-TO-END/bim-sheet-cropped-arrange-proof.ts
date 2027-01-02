import assert from "node:assert/strict";
import { runBimScopedCandidateProofV1 } from "./bim-scoped-candidate-proof.ts";
import { sheetArrangeViewportV1 } from "./bim-sheet-cropped-arrange-fixture.ts";

export const sheetCroppedArrangeScopeFilesV1=Object.freeze(["bim-sheet-cropped-arrange-browser.ts","bim-sheet-cropped-arrange-fixture.ts","bim-sheet-arrange-witness.ts"] as const);

/** 🖼️ Binds the bilingual cropped Sheet Arrange drag to an exact candidate. */
export async function sheetCroppedArrangeProofV1(sourcePin:string,candidatePin:string,signal:AbortSignal) {
  return runBimScopedCandidateProofV1(sourcePin,candidatePin,signal,{
    name:"sheet-cropped-arrange",files:sheetCroppedArrangeScopeFilesV1,
    checkResults(value) {
      assert.ok(Array.isArray(value));
      assert.deepEqual(value.map(row=>row.language),["en","de"]);
      assert.ok(value.every(row=>Object.keys(row).length===5 && row.viewport===sheetArrangeViewportV1 && row.beforeScale===100 && row.afterScale===125 && row.previewChanged===true),"Incomplete cropped Sheet Arrange proof");
      return value as Array<{language:"en"|"de";viewport:string;beforeScale:number;afterScale:number;previewChanged:true}>;
    },
  });
}
if(import.meta.main) {
  const [source,candidate,...extra]=process.argv.slice(2);
  assert.ok(source && candidate && extra.length===0,"Provide final source and candidate pins");
  const controller=new AbortController(),stop=()=>controller.abort(new Error("Scoped Sheet Arrange proof interrupted"));
  process.once("SIGINT",stop);process.once("SIGTERM",stop);
  try { console.log(JSON.stringify(await sheetCroppedArrangeProofV1(source,candidate,controller.signal))); }
  finally {process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
