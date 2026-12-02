import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {stageArtifacts} from "../../🟦️.ts";
import {declareBuildTestEnvelopeV1} from "../../../../🧪️testing/📥️invocation/🟦️.ts";

declareBuildTestEnvelopeV1({owner:"artifact-commit-guard",maximumElapsedMilliseconds:60000,capabilities:{artifacts:true}});

test("the final guard rejects both reuse and replacement without changing published bytes", async () => {
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Explicit test artifact directory required");
 const root=mkdtempSync(join(output,"cg-")),source=join(root,"source"),target=join(root,"published"),files=new Map([["binary",source]]),db=new Database(":memory:");
 try{
  writeFileSync(source,"original");await stageArtifacts(target,"owner",files,{leaseDirectory:root});
  let checks=0;
  for(const candidate of ["original","replacement"]){
   writeFileSync(source,candidate);
   await expect(stageArtifacts(target,"owner",files,{leaseDirectory:root,beforeCommit:async()=>{checks++;throw Error("source drift");}})).rejects.toThrow("source drift");
   const actual=readFileSync(join(target,"binary"),"utf8"),oracle=db.query("SELECT ?1 AS bytes").get("original") as {bytes:string};
   expect(actual).toBe(oracle.bytes);
  }
  expect(checks).toBe(2);
  let replacementChecks=0;
  await expect(stageArtifacts(target,"owner",files,{leaseDirectory:root,beforeCommit:async()=>{if(++replacementChecks===2)throw Error("late drift");}})).rejects.toThrow("late drift");
  expect(replacementChecks).toBe(2);
  expect(readFileSync(join(target,"binary"),"utf8")).toBe("original");
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
