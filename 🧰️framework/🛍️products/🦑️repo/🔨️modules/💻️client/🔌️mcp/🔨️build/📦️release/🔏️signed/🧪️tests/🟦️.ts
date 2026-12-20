import {describe,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {execFileSync} from "node:child_process";
import {createHash} from "node:crypto";
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requirementV1,signatureClassV1,verifyExpressionV1} from "../../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";
import {machineDirectoryV1,readMachineIdentityV1} from "../../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs";
import {releaseArtifactIdentityV1,signedReleaseBinaryV1} from "../🟦️.ts";
import modes from "./🔣️signing-modes.json" with {type:"json"};

const darwin=process.platform==="darwin",sha=(path:string)=>createHash("sha256").update(readFileSync(path)).digest("hex");
const factsOf=(path:string)=>({other:"kept",binary:{name:"repo",sha256:sha(path),bytes:statSync(path).size}});

/** 🔏️ The release receipt records the digest of the signed bytes, so every later digest check (pair, dispatcher, next install) sees the signature; the real `codesign` is the third-party oracle. */
describe("signed release binary",()=>{
 test("the release refuses failed required signing and preserves deliberate unsigned modes",async()=>{
  const directory=mkdtempSync(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"release-sign-")),oracle=new Database(":memory:");
  try{
   const classify=oracle.query<{outcome:string},[string,string|null]>("SELECT CASE WHEN ?1 = 'darwin' AND ?2 IS NOT 'off' THEN 'refuse' ELSE 'original' END AS outcome");
   const source=join(directory,"compiler-output");
   writeFileSync(source,"original compiler output",{flag:"wx",mode:0o755});
   const before=sha(source),signedIdentity=releaseArtifactIdentityV1(before,"darwin",{SEMIO_REPO_SIGNING:"auto"},"a".repeat(40));
   expect(signedIdentity).not.toBe(before);
   for(const row of modes){
    expect(classify.get(row.platform,row.mode)?.outcome).toBe(row.outcome);
    const evidence=factsOf(source),facts={...evidence,binary:{...evidence.binary,name:row.name}};
    const environment:Record<string,string>=row.mode===null?{}:{SEMIO_REPO_SIGNING:row.mode};
    expect(releaseArtifactIdentityV1(before,row.platform,environment,"a".repeat(40))).toBe(row.outcome==="refuse"?signedIdentity:before);
    const tools:string[]=[];
    const result=signedReleaseBinaryV1(source,facts,directory,{platform:row.platform,environment,home:join(directory,"stub"),run:tool=>{tools.push(tool);return {status:1,output:"boom"};}});
    if(row.outcome==="refuse"){
     await expect(result).rejects.toThrow("openssl is not available");
     expect(tools.length).toBeGreaterThan(0);
    }else{
     expect(await result).toEqual({source,facts});
     expect(tools).toHaveLength(0);
    }
    expect(sha(source)).toBe(before);
   }
  }finally{oracle.close();rmSync(directory,{recursive:true,force:true});}
 });
 test("the release refuses an existing identity if strict verification fails",async()=>{
  const directory=mkdtempSync(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"release-sign-"));
  try{
   const home=join(directory,"stub"),machine=machineDirectoryV1(home),leaf="a".repeat(40);
   mkdirSync(machine,{recursive:true});
   const keychain=join(machine,"semio-signing.keychain-db");
   writeFileSync(keychain,"fixture", {flag:"wx"});
   writeFileSync(join(machine,"keychain.pass"),"fixture", {flag:"wx"});
   writeFileSync(join(machine,"identity.json"),JSON.stringify({version:2,sha1:leaf,keychain}), {flag:"wx"});
   const source=join(directory,"compiler-output");
   writeFileSync(source,"original compiler output",{flag:"wx",mode:0o755});
   const facts=factsOf(source),requirement=requirementV1("repo",leaf),verified=verifyExpressionV1(requirement);
   let verifierStatus=1;
   const options={home,platform:"darwin",environment:{},run:(tool:string,args:string[])=>{
    if(tool==="security"&&args[0]==="find-identity")return {status:0,output:leaf};
    if(tool==="codesign"&&args[0]==="-d")return {status:0,output:requirement};
    expect(tool).toBe("codesign");
    expect(args.slice(0,3)).toEqual(["--verify","--strict",`-R=${verified}`]);
    return {status:verifierStatus,output:verifierStatus===0?"":"existing signature verification refused"};
   }};
   await expect(signedReleaseBinaryV1(source,facts,directory,options)).rejects.toThrow("existing signature verification refused");
   expect(sha(source)).toBe(facts.binary.sha256);
   verifierStatus=0;
   expect(await signedReleaseBinaryV1(source,facts,directory,options)).toEqual({source:join(directory,"signed-repo"),facts});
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
