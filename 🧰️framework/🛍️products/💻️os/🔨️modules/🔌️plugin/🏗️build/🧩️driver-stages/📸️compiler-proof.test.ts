import {expect,test} from "bun:test";
import {selectComponentCompilerArtifactV1} from "./📸️compiler-proof.ts";
import vectors from "./📸️compiler-proof.vectors.json";

test("same-pass evidence selects exactly one compiler output",()=>{
 for(const row of vectors){
  if(row.accept)expect(selectComponentCompilerArtifactV1(row.record,row.manifest,row.sha256).sha256,row.name).toBe(row.sha256);
  else expect(()=>selectComponentCompilerArtifactV1(row.record,row.manifest,row.sha256),row.name).toThrow();
 }
});
