import { strict as assert } from "node:assert";
import { readFile, realpath } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { managedArtifactVerifier } from "./managed-artifact-verification.ts";
import { requireKeeperAcknowledgment } from "./scoped-keeper-handshake.ts";
import { keeperJsonV1 } from "./sourcing-source-keeper-admission.ts";
import { sourcingAcceptanceCutV1 } from "./sourcing-acceptance-source.ts";

const plugins = ["sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"];

/** 🔐️ Binds every journey boundary to the exact serving owner, keeper, source cut and artifacts. */
export async function managedJourneyVerification(root:string,out:string,ownerDirectory:string,url?:string):Promise<()=>Promise<void>> {
 const generated=await realpath(join(import.meta.dir,"🗑️generated")),owner=await realpath(ownerDirectory),journeys=await realpath(out),managed=dirname(journeys);
 assert.equal(dirname(owner),generated,"Owner must be a direct generated attempt");
 assert.equal(dirname(managed),generated,"Managed journey must be a direct generated attempt");
 assert.match(basename(managed),/^managed-[0-9]+$/u,"Actual managed attempt required");
 assert.equal(basename(journeys),"journeys","Actual managed journey directory required");
 assert.notEqual(owner,managed,"Owner and managed attempt must be distinct");
 const ownerPid=Number((await readFile(join(owner,"owner.pid"),"utf8")).trim());
 assert.ok(Number.isSafeInteger(ownerPid)&&ownerPid>1,"Owner PID required");
 const ready=await keeperJsonV1(join(managed,"ready.json")),sourceReady=await keeperJsonV1(join(owner,"source-ready.json")),keeper=await keeperJsonV1(join(owner,"source-keeper.json"));
 assert.ok(ready&&sourceReady&&keeper,"Managed readiness and keeper records required");
 const cut=sourcingAcceptanceCutV1(ready.sourceCutDigest);assert.ok(cut,"Exact source cut required");
 const expected={ownerPid,ownerStarted:sourceReady.ownerStarted,managed:basename(managed),sourceCutDigest:cut.sourceDigest,ingressSha256:ready.ingressSha256};
 assert.ok(typeof expected.ownerStarted==="string"&&expected.ownerStarted.length>0);
 assert.deepEqual(sourceReady,expected,"Source readiness binding changed");
 requireKeeperAcknowledgment(keeper,expected);
 assert.ok(Number.isSafeInteger(keeper.keeperPid)&&keeper.keeperPid>1&&typeof keeper.keeperStarted==="string"&&keeper.keeperStarted.length>0,"Live keeper identity required");
 assert.ok(ready.lease&&ready.receipt&&ready.lease.variant==="sourcing"&&ready.lease.state==="serving"&&ready.receipt.variant==="sourcing"&&ready.receipt.profile==="prototype");
 assert.deepEqual(ready.receipt.plugins.map((row:{pluginId:string})=>row.pluginId).sort(),plugins,"All four Sourcing components required");
 const actualUrl=new URL("/",ready.lease.origin).href;
 assert.match(actualUrl,/^http:\/\/127\.0\.0\.1:[1-9][0-9]{3,4}\/$/u);
 if(url!==undefined)assert.equal(url,actualUrl,"Journey URL differs from serving lease");
 const activation=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation");
 const [{serveInstanceLayoutV1},{systemAncestryV1}]=await Promise.all([
  import(join(activation,"🪪️instance/🟦️.ts")),import(join(root,"🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts")),
 ]);
 const ancestry=(pid:number)=>systemAncestryV1(process.platform,pid,32);
 const layout=serveInstanceLayoutV1(root,ready.lease.owner,"sourcing","prototype",cut);
 const verifyArtifacts=managedArtifactVerifier(root,cut,layout,ready.lease,ready.receipt,keeper.sourceRoot);
 const verifyIdentity=async()=>{
  assert.equal(await realpath(ownerDirectory),owner);assert.equal(await realpath(out),journeys);
  assert.equal(Number((await readFile(join(owner,"owner.pid"),"utf8")).trim()),ownerPid);
  assert.deepEqual(await keeperJsonV1(join(managed,"ready.json")),ready,"Managed readiness changed");
  assert.deepEqual(await keeperJsonV1(join(owner,"source-ready.json")),sourceReady,"Source readiness changed");
  assert.deepEqual(await keeperJsonV1(join(owner,"source-keeper.json")),keeper,"Keeper acknowledgment changed");
  requireKeeperAcknowledgment(keeper,expected);
  assert.ok(ancestry(ownerPid).some((row:{pid:number;started:string})=>row.pid===ownerPid&&row.started===expected.ownerStarted),"Managed owner exited or changed");
  assert.ok(ancestry(keeper.keeperPid).some((row:{pid:number;started:string})=>row.pid===keeper.keeperPid&&row.started===keeper.keeperStarted),"Source keeper exited or changed");
  assert.ok(ancestry(ready.lease.pid).some((row:{pid:number;started:string})=>row.pid===ownerPid&&row.started===expected.ownerStarted),"Serve is not owned by the managed owner");
 };
 const verify=async()=>{await verifyIdentity();assert.equal(await verifyArtifacts(),expected.ingressSha256,"Held ingress changed");await verifyIdentity();};
 await verify();return verify;
}
