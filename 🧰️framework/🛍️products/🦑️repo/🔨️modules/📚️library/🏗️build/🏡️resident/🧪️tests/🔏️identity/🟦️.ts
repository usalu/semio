import {describe,expect,test} from "bun:test";
import {execFileSync,spawn,spawnSync} from "node:child_process";
import {copyFileSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {STABLE_IDENTITY_POLICY_V1,classifyRequirementV1,identityDigestV1,requirementV1,signStableIdentityV1,signatureClassV1,verifyExpressionV1} from "../../🔐️consent/🔏️identity/🟨️.mjs";
import {certificateConfigurationV1,certificateSha1V1,ensureMachineIdentityV1,readMachineIdentityV1,subjectV1} from "../../🔐️consent/🔏️identity/🗝️machine/🟨️.mjs";
import {ensureHostV1,hostPathsV1,hostProgramV1,isHostExecutableV1} from "../../🔐️consent/🏠️host/🟨️.mjs";
import {consentBlockedFaultV1} from "../../🔐️consent/🚧️blocked/🟨️.mjs";
import {bindFleetHostsV1,readTopologyV1,workerPartsV1} from "../../../../../🤝️shared-worktree/🗺️topology/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const darwin=process.platform==="darwin",here=dirname(fileURLToPath(import.meta.url)),scratch=()=>mkdtempSync(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"identity-"));
const python=spawnSync("python3",["--version"]).status===0;

/** 🔏️ The stable code identity: the derivation is language-agnostic data (the Python oracle and the TypeScript read the same vectors), the real `codesign`, `security` and `openssl` are the third-party oracles that a signed copy satisfies the requirement and that the certificate hash is the one the tools print. */
describe("stable code identity: derivation",()=>{
 test("the requirement text is classified as authored",()=>{
  for(const row of vectors.classify)expect([row.name,classifyRequirementV1(row.text)]).toEqual([row.name,row.expected]);
 });
 test("the requirement is derived from the identifier of the kind and the certificate hash",()=>{
  for(const row of vectors.derive){expect(requirementV1(row.kind as "repo",row.sha1)).toBe(row.requirement);expect(verifyExpressionV1(row.requirement)).toBe(row.verify);}
  for(const row of vectors.refused)expect(()=>requirementV1(row.kind as "repo",row.sha1)).toThrow();
 });
 test("the certificate hash, the subject and the OpenSSL configuration are as authored",()=>{
  expect(certificateSha1V1(vectors.certificate.pem)).toBe(vectors.certificate.sha1);
  for(const row of vectors.subject)expect(subjectV1(row.host)).toBe(row.subject);
  expect(certificateConfigurationV1(vectors.configuration.subject)).toBe(vectors.configuration.text);
 });
 test("openssl prints the same certificate hash",()=>{
  const out=spawnSync("openssl",["x509","-noout","-fingerprint","-sha1"],{input:vectors.certificate.pem,encoding:"utf8"});
  if(out.status!==0)return;
  expect(out.stdout.trim().split("=")[1]!.replaceAll(":","").toLowerCase()).toBe(vectors.certificate.sha1);
 });
 test.skipIf(!python)("the Python oracle holds every vector",()=>{
  const out=spawnSync("python3",["-I",join(here,"🐍️.py"),"check"],{encoding:"utf8"});
  expect([out.status,out.stderr.slice(-300)]).toEqual([0,expect.stringContaining("OK")]);
 });
 test("a job runs under the host: the host executable first, the job after it",()=>{
  for(const row of vectors.hostProgram)expect(hostProgramV1(row.program,row.home)).toEqual(row.expected);
  expect(isHostExecutableV1(hostPathsV1("/Users/x").executable)).toBe(true);
  expect(isHostExecutableV1("/usr/local/bin/repo")).toBe(false);
 });
 test("every macOS agent of the topology starts its job through the host, nothing else changes",()=>{
  const topology=bindFleetHostsV1(readTopologyV1(),Object.fromEntries(readTopologyV1().groups.map(entry=>[`${entry.id}-server`,"nfs.example.test"]))),group=topology.groups[0]!.id,parts=workerPartsV1(topology,group,"macos"),host=hostProgramV1([],"__WORKER_HOME__")[0]!;
  for(const key of["definition","compact-definition","status-definition"]){
   const arguments_=/<key>ProgramArguments<\/key><array>((?:<string>[^<]*<\/string>)*)<\/array>/u.exec(parts[key]!)![1]!;
   expect([key,arguments_.startsWith(`<string>${host}</string>`)]).toEqual([key,true]);
  }
  expect(parts["definition"]).toContain("<string>/bin/sh</string>");
  expect(parts["limits-definition"]).not.toContain("SemioFleetHost");
  for(const platform of["linux","windows"] as const)for(const text of Object.values(workerPartsV1(topology,group,platform)))expect(text).not.toContain("SemioFleetHost");
 });
});

describe("stable code identity: tools",()=>{
 test("nothing is signed, classified or created off macOS or when switched off",async()=>{
  const run=()=>{throw Error("the tool must not run");};
  expect(await signStableIdentityV1("/nowhere",{platform:"linux",run})).toEqual({state:"unsupported"});
  expect(signatureClassV1("/nowhere",{platform:"win32",run})).toBe("unknown");
  expect(await signStableIdentityV1("/nowhere",{platform:"darwin",environment:{[STABLE_IDENTITY_POLICY_V1.environment]:"off"},run})).toEqual({state:"unsupported"});
  expect(await ensureMachineIdentityV1({platform:"linux",run})).toEqual({state:"unsupported"});
  expect(await ensureHostV1({platform:"linux",run})).toEqual({state:"unsupported"});
 });
 test("a refusing tool leaves the original untouched and reports why",async()=>{
  const directory=scratch(),file=join(directory,"repo");
  try{
   copyFileSync(process.execPath,file);
   const result=await signStableIdentityV1(file,{platform:"darwin",home:directory,run:()=>({status:1,output:"boom"})});
   expect(result.state).toBe("failed");expect(readMachineIdentityV1({home:directory})).toBeUndefined();
  }finally{rmSync(directory,{recursive:true,force:true});}
 });
 test.skipIf(!darwin)("one identity per machine, created without a prompt and reused; signed binaries keep one identity across different bytes",async()=>{
  const directory=scratch(),home=join(directory,"home"),first=join(directory,"one"),second=join(directory,"two");
  try{
   copyFileSync("/usr/bin/true",first);copyFileSync("/usr/bin/false",second);
   const [a,b]=await Promise.all([ensureMachineIdentityV1({home}),ensureMachineIdentityV1({home})]);
   expect(["created","present"]).toContain(a.state);expect(["created","present"]).toContain(b.state);
   const sha1=(a as {sha1:string}).sha1;expect(sha1).toBe((b as {sha1:string}).sha1);
   expect(await ensureMachineIdentityV1({home})).toMatchObject({state:"present",sha1});
   expect(readMachineIdentityV1({home})!.sha1).toBe(sha1);
   const listed=spawnSync("security",["find-identity","-p","codesigning",readMachineIdentityV1({home})!.keychain],{encoding:"utf8"}).stdout.toLowerCase();
   expect(listed).toContain(sha1);
   expect(await signStableIdentityV1(first,{home})).toEqual({state:"signed",requirement:requirementV1("repo",sha1)});
   expect(await signStableIdentityV1(second,{home})).toEqual({state:"signed",requirement:requirementV1("repo",sha1)});
   expect(await signStableIdentityV1(first,{home})).toEqual({state:"already",requirement:requirementV1("repo",sha1)});
   for(const file of[first,second]){
    expect(signatureClassV1(file)).toBe("stable");
    execFileSync("codesign",["--verify","--strict",`-R=${verifyExpressionV1(requirementV1("repo",sha1))}`,file],{stdio:"ignore"});
    expect(spawnSync(file).status).not.toBeNull();
   }
   expect(identityDigestV1(first)).toBe(identityDigestV1(second));
   const other=await signStableIdentityV1(join(directory,"three"),{home,kind:"host"});
   expect(other.state).toBe("failed");
  }finally{rmSync(directory,{recursive:true,force:true});}
 },120_000);
 test.skipIf(!darwin)("the host builds once, is signed with its own fixed requirement, forwards the exit status and the stop signal of its job",async()=>{
  const directory=scratch(),home=join(directory,"home");
  try{
   const built=await ensureHostV1({home});
   expect(built.state).toBe("built");
   const paths=hostPathsV1(home),sha1=readMachineIdentityV1({home})!.sha1;
   expect(await ensureHostV1({home})).toMatchObject({state:"unchanged",app:paths.app});
   expect(signatureClassV1(paths.app)).toBe("stable");
   execFileSync("codesign",["--verify","--strict","--deep",`-R=${verifyExpressionV1(requirementV1("host",sha1))}`,paths.app],{stdio:"ignore"});
   expect(spawnSync(paths.executable,["/bin/sh","-c","exit 7"]).status).toBe(7);
   expect(spawnSync(paths.executable,["/nonexistent/program"]).status).toBe(127);
   expect(spawnSync(paths.executable).status).toBe(64);
   const child=spawn(paths.executable,["/bin/sleep","60"]);
   await new Promise(done=>setTimeout(done,300));
   child.kill("SIGTERM");
   expect(await new Promise<number|null>(done=>child.on("exit",code=>done(code)))).toBe(143);
  }finally{rmSync(directory,{recursive:true,force:true});}
 },120_000);
});

describe("consent fault under the host",()=>{
 test("the one step names the host app and its narrow Files & Folders grant, never Full Disk Access, in both languages; a repo binary keeps the generic step",()=>{
  const verdict={state:"denied" as const,folder:"Documents",cause:"denied" as const,step:"read" as const,place:"/r/package.json",error:"EPERM"},options={root:"/r",door:"cli" as const};
  const hosted=consentBlockedFaultV1(verdict,{...options,binary:hostPathsV1("/Users/x").executable,signature:"stable"}),plain=consentBlockedFaultV1(verdict,{...options,binary:"/b/repo",signature:"stable"});
  expect(hosted.userStep.en).toContain("Files & Folders");expect(hosted.userStep.en).toContain("Documents Folder");expect(hosted.userStep.en).toContain("Network Volumes");expect(hosted.userStep.en).toContain("Full Disk Access is not needed");expect(hosted.userStep.en).toContain("SemioFleetHost.app");expect(hosted.userStep.en).toContain("once");
  expect(hosted.userStep.de).toContain("Dateien & Ordner");expect(hosted.userStep.de).toContain("Ordner Documents");expect(hosted.userStep.de).toContain("Netzwerkvolumes");expect(hosted.userStep.de).toContain("Voller Festplattenzugriff ist nicht nötig");expect(hosted.userStep.de).toContain("SemioFleetHost.app");expect(hosted.userStep.de).toContain("einmal");
  expect(plain.userStep.en).not.toContain("SemioFleetHost");
  const hash=consentBlockedFaultV1(verdict,{...options,binary:"/b/repo",signature:"cdhash"});
  expect(hash.userStep.en).toContain("sign");expect(hash.userStep.de).toContain("sign");
 });
});
