/** 🔁 Requalifies the complete inherited browser slices under the current texture contract. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {basename,relative,resolve,sep} from "node:path";
import {integratedCandidate,integratedEvidenceSlices,integratedNormal,integratedPin} from "./ifc-integrated-release-evidence.ts";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const old="ifc-texture-preview-browser.test.ts",updated="ifc-integrated-texture-correction.test.ts";
const file=(name:string)=>resolve(import.meta.dirname,name);
const ownedProof=file("ifc-r379-owned-texture-proof.ts"),solidProof=file("ifc-r379-solid-replacement-proof.ts");
export const correctionSlices=[
 {index:0,old,updated,stale:"the actual type preview renders each IFC texture corner in orientation",
  replacement:"native texture corners, authored sidedness and unsupported transforms survive one open sequence",preload:undefined},
 {index:15,old:"ifc-texture-owned-preview-browser.test.ts",updated:"ifc-texture-owned-preview-browser.test.ts",
  stale:"both direct IFC preview entry points show authored identity and repeating UVs with exact export",
  replacement:"both direct IFC preview entry points show authored identity and repeating UVs with exact export",preload:ownedProof},
 {index:25,old:"ifc-authored-solid-app-browser.test.ts",updated:"ifc-authored-solid-app-browser.test.ts",
  stale:"a complete AdvancedBrep supports orthographic inspection, native rename and exact Undo",
  replacement:"a complete AdvancedBrep supports orthographic inspection, native rename and exact Undo",preload:solidProof},
];
export const correctedFiles=(entry:(typeof correctionSlices)[number])=>integratedEvidenceSlices[entry.index]!.files
 .map(path=>basename(path)===entry.old?file(entry.updated):path);
export const correctionHeadings=(paths:string[])=>paths.map(path=>relative(process.cwd(),path).split(sep).join("/") + ":");
export async function correctionSource(){
 const sha=createHash("sha256");
 for(const path of [import.meta.path,file(updated),ownedProof,solidProof]){
  const checksum=createHash("sha256").update(await Bun.file(path).bytes()).digest("hex");
  sha.update(basename(path)+" "+checksum+"\n");
 }
 return sha.digest("hex");
}

if(import.meta.main||Bun.argv[2]==="--run-r379-texture-slice"){
 const [expected,registry]=Bun.argv.slice(3);
 assert.equal(await correctionSource(),expected);
 assert.match(registry??"",/^[0-9a-f]{64}$/u);
 const verify=async()=>{
  assert.equal((await readPinnedStandaloneIfcSite(integratedCandidate,integratedPin)).size,10);
  assert.equal((await inspectStandaloneIfcPages(integratedNormal)).sha256,integratedPin);
  assert.equal(await correctionSource(),expected);
  const registryRun=Bun.spawn(["repo","tools","exec","--light","bun","--",file("ifc-integrated-browser-sweep.ts"),"--registry"],{stdout:"pipe",stderr:"pipe"});
  const [out,error,exit]=await Promise.all([new Response(registryRun.stdout).text(),new Response(registryRun.stderr).text(),registryRun.exited]);
  assert.equal(exit,0,error);
  const marker=out.split("\n").filter(line=>line.startsWith('{"registry":'));
  assert.equal(marker.length,1);
  assert.equal(JSON.parse(marker[0]!).registry,registry);
 };
 await verify();
 for(const entry of correctionSlices){
  const slice=integratedEvidenceSlices[entry.index]!,files=correctedFiles(entry);
  const preloads=entry.preload?[entry.preload,...slice.preloads]:slice.preloads;
  const run=Bun.spawn(["repo","tools","exec","--light","bun","--","test",...preloads.flatMap(path=>["--preload",path]),...files],{
   env:{...process.env,IFC_POC_TEST_DIR:slice.candidate,IFC_POC_TEST_MANIFEST:integratedPin},stdout:"pipe",stderr:"pipe",
  });
  const [stdout,stderr,exit]=await Promise.all([new Response(run.stdout).text(),new Response(run.stderr).text(),run.exited]);
  const log=stdout+"\n"+stderr;
  process.stdout.write(log);
  assert.equal(exit,0);
  const evidence=parseFileEvidence(log,correctionHeadings(files));
  assert.equal(evidence.fail,0);
  await verify();
  console.log(JSON.stringify({correction:"r379-texture-slice",index:entry.index,registry,manifest:integratedPin,source:expected,
   files:files.map(path=>basename(path)),cases:evidence.pass,assertions:evidence.assertions}));
 }
}
