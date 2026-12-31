import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import vectors from "./🔣️.json" with {type:"json"};
import {stageArtifacts,stageVerifiedArtifactsV1} from "../../🟦️.ts";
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
  await expect(stageArtifacts(target,"owner",files,{leaseDirectory:root,beforeCommit:async()=>{if(++replacementChecks===1)throw Error("late drift");}})).rejects.toThrow("late drift");
  expect(replacementChecks).toBe(1);
  expect(readFileSync(join(target,"binary"),"utf8")).toBe("original");
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("verified publication covers every file with the observed digest",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Explicit test artifact directory required");
 const root=mkdtempSync(join(output,"cv-")),target=join(root,"published"),files=new Map<string,string>();
 const digests=new Map(Object.entries(vectors.sha256));
 try{
  for(const [name,bytes] of Object.entries(vectors.files)){
   const path=join(root,name);writeFileSync(path,bytes);files.set(name,path);
   expect(new Bun.CryptoHasher("sha256").update(bytes).digest("hex") as unknown).toBe(digests.get(name));
  }
  for(const row of vectors.cases){
   const expected=new Map(row.expected.map(name=>[name,digests.get(name)??"0".repeat(64)]));
   const publish=stageVerifiedArtifactsV1(target,"owner",files,expected,{leaseDirectory:root});
   if(row.accept)await publish;else await expect(publish).rejects.toThrow();
  }
  writeFileSync(files.get("binary")!,"changed");
  await expect(stageVerifiedArtifactsV1(target,"owner",files,digests,{leaseDirectory:root})).rejects.toThrow();
  for(const [name,bytes] of Object.entries(vectors.files))expect(readFileSync(join(target,name),"utf8")).toBe(bytes);
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("cancellation while the final commit guard awaits preserves the published generation",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Explicit test artifact directory required");
 const root=mkdtempSync(join(output,"ca-")),db=new Database(":memory:");
 try{
  for(const [index,row] of vectors.cancellations.entries()){
   const source=join(root,`source-${index}`),target=join(root,`target-${index}`),files=new Map([["binary",source]]);
   if(row.prior!==null){writeFileSync(source,row.prior);await stageArtifacts(target,"owner",files,{leaseDirectory:root});}
   const marker=row.prior===null?undefined:readFileSync(join(target,".semio-artifact.json"));
   writeFileSync(source,row.next);const controller=new AbortController(),reason=Error("cancelled at commit guard");let checks=0;
   await expect(stageArtifacts(target,"owner",files,{leaseDirectory:root,signal:controller.signal,beforeCommit:async()=>{checks++;controller.abort(reason);await Promise.resolve();}})).rejects.toThrow("cancelled at commit guard");
   expect(checks).toBe(1);
   const expected=db.query("select ?1 as bytes").get(row.prior) as {bytes:string|null};
   if(expected.bytes===null)expect(()=>readFileSync(join(target,"binary"))).toThrow();
   else{expect(readFileSync(join(target,"binary"),"utf8")).toBe(expected.bytes);expect(readFileSync(join(target,".semio-artifact.json"))).toEqual(marker);}
  }
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
