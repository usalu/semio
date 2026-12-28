import {afterAll,expect,test} from "bun:test";
import {chmodSync,cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {basename,dirname,join} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import {fleetFetchContextV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {syncFleetIdentityV1} from "../../../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {readBuiltArtifactsManifestV1,shareBuiltArtifactsV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1 as P,greenReceiptsV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {GREEN_CONTRACTS_V1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {recordedGreenContractsV1,recordRetainedGreenContractsV1,requireGreenPublicationV1} from "../🟦️.ts";
import {greenContractRecoveryV1} from "../../../📥️installation/🟦️.ts";
import {writeReleasedHoldsV1} from "../../../../../📚️library/🏗️build/✋️holds/📤️publication/🧪️tests/🧫️released.ts";

/** 🩹️ Contract: the green publication of a release origin's install recovers a missing contract record through the wiring of the install (`greenContractRecoveryV1` → `recoverRetainedGreenContractsV1` → `recordRetainedGreenContractsV1`) before it publishes: the record is written only after the confirmation of the exact release, then the generation is published; a failed confirmation writes no record and the install refuses once with the reason in both languages. The proofs of the signed pair and of the frozen source cut are ports of the recovery (their own laws are `retained-recovery.test.ts`); the publication, the wiring, the recovery and the record writer run for real.
 * @see ../📎️recovery.ts
 * @see ../../../📥️installation/🟦️.ts `greenContractRecoveryV1` */
const scratch:string[]=[];
const directory=(label:string)=>{const path=mkdtempSync(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),`green-recovery-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const template=directory("identity");mkdirSync(join(template,".cache","f"),{recursive:true});writeFileSync(join(template,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:template,key:"k"}));
await syncFleetIdentityV1({root:template});
const workspace=join(import.meta.dir,"..","..","..","..","..","..","..","..",".."),contractBytes=GREEN_CONTRACTS_V1.map(row=>readFileSync(join(workspace,...row.path.split("/"))));
const host={platform:"darwin",arch:"arm64"},closure="a".repeat(64),generation="d".repeat(64);
const sha=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");

/** 🏭️ A release origin whose build left its output but no contract record (as a release restored from the artifact cache does). */
const origin=async()=>{
 const store=directory("store"),root=directory("machine");
 for(const row of GREEN_CONTRACTS_V1){const target=join(root,...row.path.split("/"));mkdirSync(dirname(target),{recursive:true});writeFileSync(target,readFileSync(join(workspace,...row.path.split("/"))));}
 mkdirSync(join(root,".cache","f"),{recursive:true});cpSync(join(template,".cache","f","identity"),join(root,".cache","f","identity"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:store,key:"k"}));
 writeReleasedHoldsV1(root);
 mkdirSync(join(store,"v1","origins","g1-m01"),{recursive:true});cpSync(join(template,".cache","f","identity","registration.json"),join(store,"v1","origins","g1-m01","fleet-auth.json"));
 const base=join(root,"out"),binary=join(base,"repo");mkdirSync(base,{recursive:true});
 const context=fleetFetchContextV1({},root,{storeRoot:store,remote:undefined});
 await shareBuiltArtifactsV1({kind:"native-repo",name:P.name,sourceClosure:closure,identity:"signed",base,artifacts:["repo","release-source.json"],executables:["repo"],context,host,say:()=>{},environment:{}},async()=>{
  writeFileSync(binary,Buffer.concat([Buffer.from("#!/bin/sh\nexit 0\n"),...contractBytes]));chmodSync(binary,0o755);
  writeFileSync(join(base,"release-source.json"),JSON.stringify({version:1,source:closure,toolchainIdentity:"f".repeat(64),binary:{name:"repo"}})+"\n");
 });
 expect(recordedGreenContractsV1(binary),"the build left no contract record").toBeUndefined();
 return {store,root,base,binary,context};
};

/** 🔌️ The recovery of `📎️recovery.ts` with its proofs of the signed pair and of the frozen cut as ports; the record writer is the real one. `refuse` makes the confirmation of the exact release fail. */
const recovery=async(machine:Awaited<ReturnType<typeof origin>>,events:string[],refuse:boolean)=>{
 const manifest=(await readBuiltArtifactsManifestV1(machine.base))!,frontend=manifest.artifacts.find(row=>row.path==="repo")!,receipt=manifest.artifacts.find(row=>row.path==="release-source.json")!;
 const dispatcher={name:"repo-dispatch",sha256:"c".repeat(64),bytes:10},retained={...manifest,artifacts:[...manifest.artifacts,{path:dispatcher.name,sha256:dispatcher.sha256,bytes:dispatcher.bytes}]};
 const proof={sourceDigest:closure,binaryDigest:frontend.sha256,receiptDigest:receipt.sha256,receiptBytes:receipt.bytes,frontend:{name:"repo",sha256:frontend.sha256,bytes:frontend.bytes},dispatcher};
 const {recoverRetainedGreenContractsV1}=await loadProductFunctionsV1(new URL("../📎️recovery.ts",import.meta.url),["recoverRetainedGreenContractsV1"],{
  basename,dirname,join,identityInputs:["rust-toolchain.toml",".cargo/config.toml"],GREEN_CONTRACTS_V1,release:{definitions:{publication:{const:{filename:"release-source.json"}}}},
  unavailable:()=>Error("Exact signed retained Green contracts could not be recovered / Exakte signierte Green-Verträge konnten nicht wiederhergestellt werden"),
  checkResourceLeaseControl:()=>1,checkoutSnapshotBaseV1:()=>"/cuts",checkoutSnapshotIdV1:()=>"cut",
  async withNativeRepoReleaseArtifactProofV1(_options:unknown,body:(value:unknown,recheck:()=>Promise<void>)=>Promise<unknown>){
   return body(proof,async()=>{events.push(existsSync(join(machine.root,P.contractsDirectory))?"confirm-after-record":"confirm-before-record");if(refuse)throw Error("Release receipt identity changed");});
  },
  async withExistingCheckoutExtentV1(_origin:string,_path:string,digest:string,_selection:unknown,_signal:AbortSignal,body:(value:unknown)=>Promise<unknown>){return body({root:machine.root,digest});},
  builtArtifactsIdentityV1:()=>"raw",readBuiltArtifactsManifestV1:async()=>retained,
  releaseArtifactSigningV1:()=>({identity:()=>"signed",verify:()=>true}),requireCheckoutExtentV1:async()=>{},
  recordRetainedGreenContractsV1:(options:Parameters<typeof recordRetainedGreenContractsV1>[0])=>{events.push("record");return recordRetainedGreenContractsV1({...options,retained:manifest});},
 });
 return recoverRetainedGreenContractsV1;
};

const control={signal:new AbortController().signal} as never;
const wiring=(machine:Awaited<ReturnType<typeof origin>>,recover:never)=>greenContractRecoveryV1({workspace:machine.root,binary:machine.binary,platform:"darwin",leaseDirectory:join(machine.root,"leases"),control,expectedRelease:{binaryDigest:"b".repeat(64),receiptDigest:"e".repeat(64)},check:()=>{},checkActive:()=>{}},recover);

test("the install's green publication recovers a missing contract record before it publishes: confirmation, then record, then receipt",async()=>{
 const machine=await origin(),events:string[]=[],said:string[]=[];
 await requireGreenPublicationV1({binary:machine.binary,context:machine.context,generation,environment:{SEMIO_LANGUAGE:"en"},host,say:line=>said.push(line),...wiring(machine,await recovery(machine,events,false) as never)});
 expect(events).toEqual(["record","confirm-before-record"]);
 const recorded=recordedGreenContractsV1(machine.binary);
 expect(recorded).toBeDefined();
 const receipts=greenReceiptsV1(machine.store,"darwin-arm64");
 expect(receipts.map(row=>[row.binary.sha256,row.contracts])).toEqual([[sha(readFileSync(machine.binary)),recorded]]);
 expect(said.some(line=>line.includes("published")),said.join("\n")).toBe(true);
});

test("a failed confirmation writes no record, publishes nothing and the install refuses once with the reason in both languages",async()=>{
 const machine=await origin(),events:string[]=[],said:string[]=[];
 const refused=await requireGreenPublicationV1({binary:machine.binary,context:machine.context,generation,environment:{},host,say:line=>said.push(line),...wiring(machine,await recovery(machine,events,true) as never)}).then(()=>undefined,(error:Error)=>error);
 expect(refused).toBeInstanceOf(Error);
 expect(recordedGreenContractsV1(machine.binary)).toBeUndefined();
 expect(existsSync(join(machine.root,P.contractsDirectory))).toBe(false);
 expect(greenReceiptsV1(machine.store,"darwin-arm64")).toEqual([]);
 const reason=/Exact signed retained Green contracts could not be recovered \/ Exakte signierte Green-Verträge konnten nicht wiederhergestellt werden/u;
 expect(said.filter(line=>reason.test(line)),said.join("\n")).toHaveLength(1);
 expect(reason.test(refused!.message)).toBe(true);
});

test("without a verified release there is nothing to recover from and the publication refuses as before",async()=>{
 const machine=await origin();
 expect(greenContractRecoveryV1({workspace:machine.root,binary:machine.binary,platform:"darwin",leaseDirectory:"/l",control,expectedRelease:undefined,check:()=>{},checkActive:()=>{}})).toEqual({});
 await expect(requireGreenPublicationV1({binary:machine.binary,context:machine.context,generation,environment:{SEMIO_LANGUAGE:"en"},host,say:()=>{}})).rejects.toThrow("no contract record");
});
