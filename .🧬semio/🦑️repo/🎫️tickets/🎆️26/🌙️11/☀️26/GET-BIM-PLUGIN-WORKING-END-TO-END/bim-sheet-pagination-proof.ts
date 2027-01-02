import assert from "node:assert/strict";
import { runBimScopedCandidateProofV1 } from "./bim-scoped-candidate-proof.ts";

export const sheetPaginationScopeFilesV1 = Object.freeze([
  "bim-sheet-pagination-browser.ts", "bim-sheet-pagination-fixture.ts",
  "bim-sheet-cropped-arrange-fixture.ts", "bim-outline-exact-pages.ts",
] as const);

/** 📄 Binds the exact Sheet keyboard pagination proof to the checked compact candidate. */
export async function sheetPaginationProofV1(source: string, candidate: string, signal: AbortSignal) {
  return runBimScopedCandidateProofV1(source,candidate,signal,{
    name:"sheet-pagination",files:sheetPaginationScopeFilesV1,
    checkResults(value) {
      assert.ok(Array.isArray(value));
      assert.deepEqual(value.map(row=>row.language),["en","de"]);
      assert.ok(value.every(row=>Object.keys(row).length===3 && row.targets===130 && row.selected==="vp-pagination-001"),
        "Incomplete mounted Sheet pagination result");
      return value as Array<{language:"en"|"de";targets:130;selected:"vp-pagination-001"}>;
    },
  });
}

if (import.meta.main) {
  const [source,candidate,...extra]=process.argv.slice(2);
  assert.ok(source && candidate && extra.length===0,"Provide final source and candidate pins");
  const controller=new AbortController();
  const stop=()=>controller.abort(new Error("Scoped Sheet pagination check interrupted"));
  process.once("SIGINT",stop);
  process.once("SIGTERM",stop);
  try { console.log(JSON.stringify(await sheetPaginationProofV1(source,candidate,controller.signal))); }
  finally { process.off("SIGINT",stop); process.off("SIGTERM",stop); }
}
