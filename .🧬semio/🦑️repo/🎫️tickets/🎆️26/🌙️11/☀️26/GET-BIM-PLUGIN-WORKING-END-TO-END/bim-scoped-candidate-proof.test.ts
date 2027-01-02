import {test,expect} from "bun:test";
import {runBimScopedCandidateProofV1} from "./bim-scoped-candidate-proof.ts";
test("scoped proof rejects unknown source intent before artifact access",async()=>{
 await expect(runBimScopedCandidateProofV1("a".repeat(64),"b".repeat(64),new AbortController().signal,
  {name:"scope",files:["bim-scope-browser.ts"],checkResults:v=>v},{sourceIntent:"unknown"} as never)).rejects.toThrow("Invalid BIM source intent");
});
