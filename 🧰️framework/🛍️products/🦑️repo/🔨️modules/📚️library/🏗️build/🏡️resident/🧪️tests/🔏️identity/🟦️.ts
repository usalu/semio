import {describe,expect,test} from "bun:test";
import {execFileSync} from "node:child_process";
import {copyFileSync,mkdtempSync,rmSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {STABLE_IDENTITY_POLICY_V1,classifyRequirementV1,identityDigestV1,signStableIdentityV1,signatureClassV1} from "../../🔐️consent/🔏️identity/🟨️.mjs";
import {consentBlockedFaultV1} from "../../🔐️consent/🚧️blocked/🟨️.mjs";
import vectors from "./🔣️.json" with {type:"json"};

const darwin=process.platform==="darwin";

/** 🔏️ The stable code identity: the classification is language-agnostic data (read by the Rust twin as well), the real `codesign` is the third-party oracle that the signed copy satisfies the fixed requirement. */
describe("stable code identity",()=>{
 test("the requirement text is classified as authored",()=>{
  for(const row of vectors.classify)expect([row.name,classifyRequirementV1(row.text)]).toEqual([row.name,row.expected]);
 });
 test("nothing is signed, classified or hashed by name off macOS",()=>{
  const run=()=>{throw Error("the tool must not run");};
  expect(signStableIdentityV1("/nowhere",{platform:"linux",run})).toEqual({state:"unsupported"});
  expect(signatureClassV1("/nowhere",{platform:"win32",run})).toBe("unknown");
  expect(signStableIdentityV1("/nowhere",{platform:"darwin",environment:{[STABLE_IDENTITY_POLICY_V1.environment]:"off"},run})).toEqual({state:"unsupported"});
 });
 test("a refusing tool leaves the original untouched and reports why",()=>{
  const directory=mkdtempSync(join(tmpdir(),"identity-")),file=join(directory,"repo");
  try{
   copyFileSync(process.execPath,file);const before=statSync(file).mtimeMs;
   const result=signStableIdentityV1(file,{platform:"darwin",run:()=>"boom"});
   expect(result).toEqual({state:"failed",reason:"boom"});expect(statSync(file).mtimeMs).toBe(before);
  }finally{rmSync(directory,{recursive:true,force:true});}
 });
 test.skipIf(!darwin)("a signed copy keeps one identity across different bytes, judged by codesign itself",()=>{
  const directory=mkdtempSync(join(tmpdir(),"identity-")),first=join(directory,"one"),second=join(directory,"two");
  try{
   copyFileSync("/usr/bin/true",first);copyFileSync("/usr/bin/false",second);
   expect(signStableIdentityV1(first)).toEqual({state:"signed"});
   expect(signStableIdentityV1(second)).toEqual({state:"signed"});
   expect(signStableIdentityV1(first)).toEqual({state:"already"});
   for(const file of[first,second]){
    expect(signatureClassV1(file)).toBe("stable");
    execFileSync("codesign",["--verify","--strict",`-R=${STABLE_IDENTITY_POLICY_V1.requirement.replace("designated => ","")}`,file],{stdio:"ignore"});
   }
   expect(identityDigestV1(first)).toBe(identityDigestV1(second));
  }finally{rmSync(directory,{recursive:true,force:true});}
 });
 test("a fault of a code-hash binary names the stable identity as the step, a stable one does not",()=>{
  const verdict={state:"denied" as const,folder:"Documents",cause:"denied" as const,step:"read" as const,place:"/r/package.json",error:"EPERM"};
  const options={root:"/r",binary:"/b/repo",door:"cli" as const};
  const hash=consentBlockedFaultV1(verdict,{...options,signature:"cdhash"}),stable=consentBlockedFaultV1(verdict,{...options,signature:"stable"});
  expect(hash.signature).toBe("cdhash");expect(hash.userStep.en).toContain("sign");expect(hash.userStep.de).toContain("sign");
  expect(stable.userStep.en).not.toContain("code hash");
 });
});
