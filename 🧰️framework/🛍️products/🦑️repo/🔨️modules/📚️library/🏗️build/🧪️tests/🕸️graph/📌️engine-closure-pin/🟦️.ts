/** 📌️ Contract: the private engine closure is read once per pinned invocation, so a peer's edit that lands after the command captured its implementation cannot reach the run; a refusal of a missing import names the importer, the specifier and the path it resolves to, in the same text the slice worker's waiter parses.
 * @see ../../../../🟨️ */
import{expect,test}from"bun:test";
import{mkdtempSync,mkdirSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{nxBuildEngineClosureV1,nxBuildEngineSourceFileV1}from"../../../../🟨️.mjs";
import{pinnedAuthorityReadV1,withImplementationPinV1}from"../../../📥️inputs/🔏️revision/🟨️.mjs";
import{missingImportOfV1}from"../../../🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🔕️quiet/🟨️.mjs";
import{nxEnginePolicyV1}from"../../../../⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧮️engine-digest/🟦️.ts";

test("inside a pin the closure is the first reading for every later call; outside a pin each call reads the tree again",async()=>{
 const key="nx-engine-closure:"+JSON.stringify(nxEnginePolicyV1());
 const first=nxBuildEngineClosureV1();
 await withImplementationPinV1(()=>{
  const pinned=nxBuildEngineClosureV1(),again=nxBuildEngineClosureV1();
  expect(pinned).toEqual(first);expect(again).toEqual(pinned);
  expect(pinnedAuthorityReadV1(key,()=>({files:["after-capture"],packages:[]})).files,"the pin holds the first reading").toEqual([...first.files]);
  (pinned.files as string[]).push("mutated");expect(nxBuildEngineClosureV1().files,"callers get copies").toEqual([...first.files]);
 });
 expect(pinnedAuthorityReadV1(key,()=>"unpinned"),"outside a pin nothing is kept").toBe("unpinned");
});

test("an import that has not landed is refused with the importer, the specifier and the resolved path, and lands as soon as the file exists",()=>{
 const root=mkdtempSync(join(tmpdir(),"engine-pin-"));
 try{
  const importer=join(root,"installer","🟦️.ts");mkdirSync(join(root,"installer"),{recursive:true});writeFileSync(importer,"");
  let refused:any;try{nxBuildEngineSourceFileV1(importer,"./🧬️schema/🔣️.json");}catch(error){refused=error;}
  expect(refused.name).toBe("PrivateEngineImportMissingError");
  expect(refused).toMatchObject({importer,specifier:"./🧬️schema/🔣️.json",target:join(root,"installer","🧬️schema","🔣️.json")});
  expect(missingImportOfV1(refused.message)).toEqual({specifier:"./🧬️schema/🔣️.json",importer,target:refused.target});
  mkdirSync(join(root,"installer","🧬️schema"));writeFileSync(join(root,"installer","🧬️schema","🔣️.json"),"{}");
  expect(nxBuildEngineSourceFileV1(importer,"./🧬️schema/🔣️.json")).toBe(join(root,"installer","🧬️schema","🔣️.json"));
 }finally{rmSync(root,{recursive:true,force:true});}
});
