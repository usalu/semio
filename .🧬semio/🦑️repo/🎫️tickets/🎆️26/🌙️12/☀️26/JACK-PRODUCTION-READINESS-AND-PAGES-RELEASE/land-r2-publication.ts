import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {join,relative} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {publicationPhysicalHashV1,proveFinalRowsV1} from "./o1-final-proof";
import {o12StageId,proveJackPublicationSuccessorV1,readJackNativePublicationRowsV1,readJackPublicationRowsV2} from "./o2-final-proof";
import {verifyO12StageV1} from "./prepare-o12-stage";
import {verifyR2PreparationSelectionV1} from "./r2-preparation-verifier";
import {requireManagedR2SourceCut} from "./r2-managed-cut";
import {r2ContinuationCutLines,r2OpeningCutLine} from "./release-r2-cut";
import {requireReleaseRunCut,requireSingleLandedBatchV1} from "./release-run-cut";
import {readCompletedRepoRunV1,runRecordedRepoV1} from "./repo-recorded-child";
import {verifyCompactLandToolV1} from "./wait-for-compact-land-tool";
import {releaseComponentPins} from "./verify-component-snapshot";

const corePin="3381e609476379eae9eb970a4f239930231aa0b3a6afced648e7d598a8bcbb2f";
const openingPin="5ff70b44b1bcefa2fc58aa2a964744056cfe70bb0c02c8d3c49cbbb3872f7f88";
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
type Entry=Readonly<{path:string;op:string;base:string|null;after:string|null}>;
const ordered=(entries:readonly Entry[])=>entries.map(({path,op,base,after})=>({path,op,base,after})).sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);

async function main(){
 const [landingRun,cancellationRun,editorRun,lockRun,oldPrepRun,preparationRun,managedRun,...extra]=process.argv.slice(2);
 assert(landingRun&&cancellationRun&&editorRun&&lockRun&&oldPrepRun&&preparationRun&&managedRun&&extra.length===0);
 const root=process.cwd(),ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),scope=relative(root,ticket);
 assert(scope&&!scope.startsWith(".."));
 const script=(name:string,...args:string[])=>["tools","exec","--light","bun","--",join(scope,name),...args];
 const cut={cancellationRun,editorRun,lockRun,preparationRun,managedRun};
 const continuation=r2ContinuationCutLines({landingRun,oldPrepRun,...cut});
 const nativeArgs=script("land-current-jack-r2.ts",cancellationRun,editorRun,lockRun,oldPrepRun,preparationRun,managedRun);
 const managedArgs=script("nq-r2-gate.ts",oldPrepRun,preparationRun);
 const lock=preparePersistentPhysicalLockV1(join(generated,"jack-browser-descriptor-dispatch.l")),stop=new AbortController(),interrupt=()=>stop.abort();
 const hash=(path:string)=>publicationPhysicalHashV1(root,path);
 const verifyProducers=async()=>{
  assert.equal(sha(await readFile(join(ticket,"land-core-steady2.ts"))),corePin);
  assert.equal(sha(await readFile(join(ticket,"land-opening-retirement2.ts"))),openingPin);
 };
 try{
  assert(lock.tryLock("exclusive"),"The Jack descriptor already has an owner");
  process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
  const [native,managed,selection]=await Promise.all([
   readCompletedRepoRunV1(root,landingRun,nativeArgs),
   readCompletedRepoRunV1(root,managedRun,managedArgs),
   verifyR2PreparationSelectionV1({root,oldRun:oldPrepRun,selectedRun:preparationRun}),
  ]);
  requireReleaseRunCut(native.log,cut);
  requireManagedR2SourceCut(managed.log,selection);
  assert(managed.record.finishedAtMs<=native.record.startedAtMs);
  await verifyCompactLandToolV1(root);
  await verifyProducers();
  const [nt,publication,stage]=await Promise.all([
   readJackNativePublicationRowsV1(generated),
   readJackPublicationRowsV2(generated),
   verifyO12StageV1(generated),
  ]);
  await proveFinalRowsV1([...nt.files.filter(row=>!row.path.endsWith("Cargo.lock")),...publication.transport,...publication.peers],nt.deletes,hash);
  for(const entry of stage.entries)assert.equal(await hash(entry.path),entry.base,"Publication base differs: "+entry.path);
  assert.deepEqual(await readCompletedRepoRunV1(root,landingRun,nativeArgs),native);
  assert.deepEqual(await readCompletedRepoRunV1(root,managedRun,managedArgs),managed);
  lock.verify();
  const o12=await runRecordedRepoV1(root,["land","batch","--json","--no-rebase",join(scope,"🗑️generated",o12StageId)],stop.signal);
  assert.deepEqual(ordered(requireSingleLandedBatchV1(o12.log,o12StageId).entries),ordered(stage.entries));
  await proveJackPublicationSuccessorV1(root,generated);
  await verifyProducers();
  lock.verify();
  const core=await runRecordedRepoV1(root,script("land-core-steady2.ts",o12.record.id),stop.signal);
  await verifyProducers();
  lock.verify();
  const opening=await runRecordedRepoV1(root,script("land-opening-retirement2.ts",core.record.id,o12.record.id),stop.signal);
  await verifyProducers();
  console.log(r2OpeningCutLine({o12Run:o12.record.id,coreRun:core.record.id,producerRun:opening.record.id}));
  lock.verify();
  for(const pin of releaseComponentPins)assert.equal(await hash(pin.path),pin.sha256,pin.path);
  await runRecordedRepoV1(root,["dev","browser-describe","trinity"],stop.signal);
  for(const line of continuation)console.log(line);
 }finally{
  process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",interrupt);lock.close();
 }
}

if(import.meta.main)await main();
