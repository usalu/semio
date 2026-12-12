from pathlib import Path
import hashlib,json,difflib
root=Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden");ticket=Path(__file__).parent
schema={"$schema":"http://json-schema.org/draft-07/schema#","title":"Bounded Warden Disk Handover Ready","type":"object","additionalProperties":False,"required":["version","nonce","generation","parentPid","parentStart","childPid","childStart","epoch","disk"],"properties":{"version":{"const":1},"nonce":{"type":"string","pattern":"^[0-9a-f]{32}$"},"generation":{"type":"string","pattern":"^[0-9a-f]{64}$"},"parentPid":{"type":"integer","minimum":1},"parentStart":{"type":"string","minLength":1,"maxLength":128},"childPid":{"type":"integer","minimum":1},"childStart":{"type":"string","minLength":1,"maxLength":128},"epoch":{"type":"integer","minimum":1},"disk":{"type":"object"}}}
module='''export type DiskReadyIdentityV1=Readonly<{nonce:string;generation:string;parentPid:number;parentStart:string;childPid:number;childStart:string;epoch:number;deadlineMs:number;maximumAgeMs:number}>;
export type DiskReadyV1=Readonly<{version:1;nonce:string;generation:string;parentPid:number;parentStart:string;childPid:number;childStart:string;epoch:number;disk:Readonly<{pid:number;atMs:number;mode:string;enabled:boolean;volume?:unknown;images?:unknown}>}>;
export type DiskTransferResultV1="rejected"|"activated"|"preserved"|"unknown";
export type DiskTransferGuardV1=Readonly<{heldByPredecessor:(expected:DiskReadyIdentityV1)=>boolean;attestCandidate:(expected:DiskReadyIdentityV1)=>boolean;validateCoverage:(disk:DiskReadyV1["disk"])=>boolean;switchAndConfirm:(expected:DiskReadyIdentityV1,ready:DiskReadyV1)=>Promise<DiskTransferResultV1>}>;
export type DiskTransferPortsV1=Readonly<{now:()=>number;validateEnvelope:(value:unknown)=>boolean;validateDisk:(value:unknown)=>boolean;withPhysicalGate:(work:(guard:DiskTransferGuardV1)=>Promise<DiskTransferResultV1>)=>Promise<DiskTransferResultV1>}>;

/** 🛂️ Checks a bounded dry disk observation within the authority gate before switching. */
export async function tryDiskHandoverV1(expected:DiskReadyIdentityV1,ready:unknown,ports:DiskTransferPortsV1):Promise<DiskTransferResultV1>{
 try{
  const proof=structuredClone(ready) as DiskReadyV1;expected=Object.freeze({...expected});
  if(!ports.validateEnvelope(proof))return "rejected";
  return await ports.withPhysicalGate(async guard=>{
  const at=ports.now(),disk=proof.disk;
  if(!guard.heldByPredecessor(expected))return "unknown";
  if(!Number.isSafeInteger(at)||!Number.isSafeInteger(expected.deadlineMs)||!Number.isSafeInteger(expected.maximumAgeMs)||expected.maximumAgeMs<0||at>=expected.deadlineMs||proof.version!==1||proof.nonce!==expected.nonce||proof.generation!==expected.generation||proof.parentPid!==expected.parentPid||proof.parentStart!==expected.parentStart||proof.childPid!==expected.childPid||proof.childStart!==expected.childStart||proof.epoch!==expected.epoch||!ports.validateDisk(disk)||disk.pid!==expected.childPid||disk.mode!=="observe"||disk.enabled!==true||disk.volume===undefined||!Number.isSafeInteger(disk.atMs)||disk.atMs>at||at-disk.atMs>expected.maximumAgeMs||!guard.attestCandidate(expected)||!guard.validateCoverage(disk))return "preserved";
  return await guard.switchAndConfirm(expected,proof);
 });}catch{return "unknown";}
}
'''
items={str(root/"🤝️handover/🧬️schema/disk-ready.json"):json.dumps(schema,indent=2)+"\n",str(root/"🤝️handover/💾️disk-ready/🟦️.ts"):module}
for name in items:assert not Path(name).exists(),name
patch="".join("".join(difflib.unified_diff([],text.splitlines(keepends=True),fromfile="/dev/null",tofile="b/"+name)) for name,text in items.items());(ticket/"warden-authenticated-disk-seam.patch").write_text(patch)
w={"patchSha256":hashlib.sha256(patch.encode()).hexdigest(),"files":{name:hashlib.sha256(text.encode()).hexdigest() for name,text in items.items()},"preflightPatchSha256":"a25a1eb6bd82d5c1baba91cf9a64907c042c4ff666b6a0f0a7ee912b3fcc55ea","sourceHashes":{"loop":"4b8a82b655b9ff4db6f365155164940176cf196b729f16e958b8aca50f9c0cf6","main":"299a8794488581cf79bf3fcabf489d1cbd4aadbbfc3badc1510196ff115ee101","schema":"c68d31a3bc814af27314d41f765a1e0a5655b1c9e6c00204dcafd0c9c3979557","real":"ed86d2a240584d36cb7c300645fa0d6372c3cdd246c34bbb76973e7809e39b7d","controller":"a90ec14ebee9dbfac1e94f51656f14b781eb073bf0190eb1d1adbd26f6aed3ba","diskContract":"71beaf4c58415dceae9671db48313643f9422608d85b97c683ba168b22c12e2f","diskSchema":"9025d939c83b4a4fa8cce89f05cfcc6525ccf55a7c7e5bf8f6e01cdb0e2d3b63"}};(ticket/"warden-authenticated-disk-seam-witness.json").write_text(json.dumps(w,indent=2)+"\n");print(json.dumps(w,indent=2))
