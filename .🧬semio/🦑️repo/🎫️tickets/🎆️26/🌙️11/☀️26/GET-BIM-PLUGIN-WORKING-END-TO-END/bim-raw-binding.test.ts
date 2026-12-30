import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import { bindBimRawExportV1 } from "./bim-candidate-package.ts";
import vectors from "./bim-raw-binding.vectors.json";

for(const row of vectors) test("raw export binding "+row.name,()=>{
  const workspace="/held",source=row.source??"/held/compiler",output=row.output??"/held/export";
  const product=row.product??"bim",owner=row.owner??"os-dev:bim:react";
  const sourceProof=row.receiptSource??source,outputProof=row.receiptOutput??output;
  const sha256="d".repeat(64),files=[{path:"index.html",size:9,sha256}];
  const db=new Database(":memory:");
  try {
    const oracle=db.query(`SELECT
      ?1='bim' AND ?2='os-dev:bim:react' AND ?3=?4 AND ?5=?6
      AND instr(?3,?7||'/')=1 AND instr(?5,?7||'/')=1
      AND ?3<>?5 AND instr(?3,?5||'/')<>1 AND instr(?5,?3||'/')<>1 AS valid`)
      .get(product,owner,source,sourceProof,output,outputProof,workspace) as {valid:number};
    expect(Boolean(oracle.valid)).toBe(row.valid);
    const bind=()=>bindBimRawExportV1({schema:"semio.browser-raw-export.v1",product,owner,
      source:resolve(sourceProof),output:resolve(outputProof),files},
      {workspace:resolve(workspace),source:resolve(source),output:resolve(output)});
    if(row.valid)expect(bind()).toEqual([{path:"index.html",bytes:9,sha256}]);
    else expect(bind).toThrow();
  } finally {db.close();}
});
