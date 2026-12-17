import {describe,expect,test} from "bun:test";
import {execFileSync} from "node:child_process";
import {createHash} from "node:crypto";
import {copyFileSync,mkdtempSync,readFileSync,rmSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requirementV1,signatureClassV1,verifyExpressionV1} from "../../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";
import {readMachineIdentityV1} from "../../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs";
import {signedReleaseBinaryV1} from "../🟦️.ts";

const darwin=process.platform==="darwin",sha=(path:string)=>createHash("sha256").update(readFileSync(path)).digest("hex");
const factsOf=(path:string)=>({other:"kept",binary:{name:"repo",sha256:sha(path),bytes:statSync(path).size}});

/** 🔏️ The release receipt records the digest of the signed bytes, so every later digest check (pair, dispatcher, next install) sees the signature; the real `codesign` is the third-party oracle. */
describe("signed release binary",()=>{
 test("off macOS, switched off, or refused by the tool the compiler's binary and receipt are returned unchanged",async()=>{
  const directory=mkdtempSync(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"release-sign-"));
  try{
   const source=join(directory,"in");copyFileSync(process.execPath,source);const facts=factsOf(source),lines:string[]=[];
   expect(await signedReleaseBinaryV1(source,facts,directory,{platform:"linux"})).toEqual({source,facts});
   expect(await signedReleaseBinaryV1(source,facts,directory,{platform:"darwin",environment:{SEMIO_REPO_SIGNING:"off"}})).toEqual({source,facts});
   expect(await signedReleaseBinaryV1(source,facts,directory,{platform:"darwin",home:join(directory,"stub"),run:()=>({status:1,output:"boom"}),say:line=>lines.push(line)})).toEqual({source,facts});
   expect(lines[0]).toContain("openssl");expect(lines[0]).toContain(" / ");
  }finally{rmSync(directory,{recursive:true,force:true});}
 });
 test.skipIf(!darwin)("a signed copy has the fixed requirement and the receipt names its digest and size; the compiler's file is untouched",async()=>{
  const directory=mkdtempSync(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"release-sign-"));
  try{
   const source=join(directory,"in");copyFileSync("/usr/bin/true",source);const before=sha(source),facts=factsOf(source);
   const home=join(directory,"home"),signed=await signedReleaseBinaryV1(source,facts,directory,{home}),requirement=requirementV1("repo",readMachineIdentityV1({home})!.sha1);
   expect(sha(source)).toBe(before);expect(signed.source).not.toBe(source);
   expect(signed.facts.other).toBe("kept");expect(signed.facts.binary.sha256).toBe(sha(signed.source));expect(signed.facts.binary.bytes).toBe(statSync(signed.source).size);
   expect(signed.facts.binary.sha256).not.toBe(before);
   expect(signatureClassV1(signed.source)).toBe("stable");
   execFileSync("codesign",["--verify","--strict",`-R=${verifyExpressionV1(requirement)}`,signed.source],{stdio:"ignore"});
   const again=await signedReleaseBinaryV1(signed.source,signed.facts,directory,{home});
   expect(again.facts.binary.sha256).toBe(signed.facts.binary.sha256);
   const dispatcherSource=join(directory,"thin");copyFileSync("/usr/bin/false",dispatcherSource);
   const dispatcherInput=factsOf(dispatcherSource);
   const dispatcher=await signedReleaseBinaryV1(dispatcherSource,{binary:{...dispatcherInput.binary,name:"repo-dispatch"}},directory,{home});
   expect(sha(dispatcherSource)).toBe(dispatcherInput.binary.sha256);
   expect(dispatcher.facts.binary.sha256).toBe(sha(dispatcher.source));
   expect(dispatcher.facts.binary.sha256).not.toBe(signed.facts.binary.sha256);
   expect(dispatcher.facts.binary.bytes).toBe(statSync(dispatcher.source).size);
   execFileSync("codesign",["--verify","--strict",`-R=${verifyExpressionV1(requirement)}`,dispatcher.source],{stdio:"ignore"});
  }finally{rmSync(directory,{recursive:true,force:true});}
 },60_000);
});
