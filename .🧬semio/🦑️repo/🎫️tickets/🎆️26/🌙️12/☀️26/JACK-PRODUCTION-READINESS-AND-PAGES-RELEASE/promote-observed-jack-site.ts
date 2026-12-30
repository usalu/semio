import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, readFile, realpath, writeFile } from "node:fs/promises";
import { isAbsolute, join, relative, resolve } from "node:path";
import { verifyReleasePinCutV1 } from "./descriptor-site-watcher";
import { releaseComponentPins } from "./verify-component-snapshot";
import { releaseRunId, requireOpeningRetirementReleaseLinkV1 } from "./release-run-cut";
import { verifyOpeningRetirementLandingV1 } from "./opening-retirement-consumer";
import { requireR2OpeningCut, requireR2ContinuationCut } from "./release-r2-cut";
import { verifyOpeningRetirement2LandingV1 } from "./opening2-retirement-consumer";

type Source = Readonly<{sourceRoot:string;sourceSnapshotDigest:string;parentRunId:string;descriptorRunId:string;parentLogSha256:string;parentRecordSha256:string}>;
const sha = (bytes:Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const digest = /^[a-f0-9]{64}$/u;
const siteNamePattern = /^[a-z][a-z0-9-]{0,15}$/u;
const releaseLsp = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🔨️modules/🧠️lsp";

function admitObservedBase(handoffBytes:Buffer, observationBytes:Buffer, site:string, observerReceipt:string, manifest:Buffer, workspace:string,version:"v1"|"v2") {
  const handoff=JSON.parse(handoffBytes.toString("utf8")),observed=JSON.parse(observationBytes.toString("utf8"));
  assert.equal(handoff.schema,"semio.jack.descriptor-site-handoff/"+version);assert.equal(observed.schema,"semio.jack.browser-site-observer/v1");
  assert.equal(handoff.site,site);assert.equal(observed.site,site);assert.equal(observed.cwd,workspace);assert.equal(handoff.observerReceipt,observerReceipt);
  assert.equal(handoff.observerReceiptSha256,sha(observationBytes));assert.equal(observed.manifestSha256,sha(manifest));
  assert.equal(observed.siteId,JSON.parse(manifest.toString("utf8")).site);assert.match(observed.siteId,/^[a-f0-9]{16}$/u);
  const source:Source=handoff.source;assert(source&&isAbsolute(source.sourceRoot));assert.match(source.sourceSnapshotDigest,digest);
  assert.equal(source.sourceSnapshotDigest,observed.sourceSnapshotDigest);assert.deepEqual(handoff.releasePins,releaseComponentPins);
  assert.match(source.parentLogSha256,digest);assert.match(source.parentRecordSha256,digest);
  return {handoff,source,manifestSha256:observed.manifestSha256 as string};
}

/** 🗂️ Binds the release handoff to the exact recorded site and publisher observation. */
export function admitObservedPublication(handoffBytes:Buffer, observationBytes:Buffer, site:string, observerReceipt:string, manifest:Buffer, workspace:string) {
  const {handoff,source,manifestSha256}=admitObservedBase(handoffBytes,observationBytes,site,observerReceipt,manifest,workspace,"v1");
  const openingLink:ReturnType<typeof requireOpeningRetirementReleaseLinkV1>=handoff.openingLink;
  assert(openingLink&&Object.keys(openingLink).sort().join(",")==="coreRun,o1Run,producerRun");
  const runIds=[source.parentRunId,source.descriptorRunId,openingLink.o1Run,openingLink.coreRun,openingLink.producerRun];for(const id of runIds)assert.match(id,releaseRunId);assert.equal(new Set(runIds).size,runIds.length);
  const openingEvidence:Awaited<ReturnType<typeof verifyOpeningRetirementLandingV1>>=handoff.openingEvidence;
  assert.equal(openingEvidence?.descriptorDigest,source.sourceSnapshotDigest);assert.equal(openingEvidence.receipt.coreRun,openingLink.coreRun);assert.equal(openingEvidence.receipt.o1Run,openingLink.o1Run);assert.equal(openingEvidence.coreEvidence.receipt.priorRun,openingLink.o1Run);
  return {source,openingLink,openingEvidence,manifestSha256,pins:releaseComponentPins};
}

/** 🪪 Admits a v2 handoff with its exact reconciled opening identities. */
export function admitObservedPublication2(handoffBytes:Buffer, observationBytes:Buffer, site:string, observerReceipt:string, manifest:Buffer, workspace:string) {
  const {handoff,source,manifestSha256}=admitObservedBase(handoffBytes,observationBytes,site,observerReceipt,manifest,workspace,"v2");
  const openingLink:ReturnType<typeof requireR2OpeningCut>=handoff.openingLink;
  assert(openingLink&&Object.keys(openingLink).sort().join(",")==="coreRun,o12Run,producerRun");
  const runIds=[source.parentRunId,source.descriptorRunId,openingLink.o12Run,openingLink.coreRun,openingLink.producerRun];for(const id of runIds)assert.match(id,releaseRunId);assert.equal(new Set(runIds).size,runIds.length);
  const openingEvidence:Awaited<ReturnType<typeof verifyOpeningRetirement2LandingV1>>=handoff.openingEvidence;
  assert.equal(openingEvidence?.descriptorDigest,source.sourceSnapshotDigest);assert.equal(openingEvidence.receipt.coreRun,openingLink.coreRun);assert.equal(openingEvidence.receipt.o12Run,openingLink.o12Run);assert.equal(openingEvidence.coreEvidence.receipt.priorRun,openingLink.o12Run);
  return {source,openingLink,openingEvidence,manifestSha256,pins:releaseComponentPins};
}

/** 🧾 Extracts and checks both exact reconciled continuation markers from the authenticated parent log. */
export function requireR2PromotionCutV1(log:string){
  const lines=log.split(/\r?\n/u),prep=lines.filter(line=>line.startsWith("[jack-r2-preparation-run] ")),cuts=lines.filter(line=>line.startsWith("[jack-release-continuation] "));
  assert.equal(prep.length,1);assert.equal(cuts.length,1);const oldPrepRun=prep[0]!.slice("[jack-r2-preparation-run] ".length),cut=JSON.parse(cuts[0]!.slice("[jack-release-continuation] ".length));
  assert.deepEqual(Object.keys(cut).sort(),["landingRun","cancellationRun","editorRun","lockRun","preparationRun","managedRun"].sort());
  const result={oldPrepRun,...cut};requireR2ContinuationCut(log,result);return result as Parameters<typeof requireR2ContinuationCut>[1];
}

async function main() {
  const [siteName,targetPath,mode,...extra] = process.argv.slice(2);
  const attempt=extra.length===2&&extra[0]==="--attempt"?extra[1]:undefined;
  assert(siteName && siteNamePattern.test(siteName) && targetPath && (mode===undefined||mode==="--r2") && (extra.length===0||(mode==="--r2"&&attempt!==undefined&&siteNamePattern.test(attempt))),"Pass the observed site name and Pages checkout");
  const r2=mode==="--r2";
  const ticket = await realpath(import.meta.dirname);
  const workspace = await realpath(resolve(ticket,"../../../../../../.."));
  assert.equal(await realpath(process.cwd()),workspace);
  const generated = await realpath(join(ticket,"🗑️generated"));
  const site = join(generated,siteName);
  assert.equal(await realpath(site),site);
  const target = await realpath(targetPath);
  assert.notEqual(site,target);
  const handoff = join(generated,siteName+"-handoff.json");
  const observer = join(generated,siteName+"-observer.json");
  const manifest = join(site,"semio-site.json");
  const request = join(generated,(attempt??siteName)+"-export.json");
  const output = join(generated,(attempt??siteName)+"-promotion");
  const stop = new AbortController();
  const interrupt = () => stop.abort();
  process.once("SIGINT",interrupt);
  process.once("SIGTERM",interrupt);
  try {
    const evidence = await Promise.all([handoff,observer,manifest].map(path=>readFile(path,{signal:stop.signal})));
    const [handoffBytes,observerBytes,manifestBytes] = evidence as [Buffer,Buffer,Buffer];
    const accepted = r2 ? admitObservedPublication2(handoffBytes,observerBytes,site,observer,manifestBytes,workspace) : admitObservedPublication(handoffBytes,observerBytes,site,observer,manifestBytes,workspace);
    const recheck = async () => {
      for (const [index,path] of [handoff,observer,manifest].entries()) {
        assert((await readFile(path,{signal:stop.signal})).equals(evidence[index]!),path);
      }
    };
    const run = async (args:string[],label:string) => {
      stop.signal.throwIfAborted();
      console.log("Running " + label + ".");
      const env:NodeJS.ProcessEnv = {...process.env};
      delete env.SEMIO_RUN_ID;
      delete env.SEMIO_RUN_DIRECTORY;
      const child = Bun.spawn(["repo",...args],{cwd:workspace,env,stdin:"ignore",stdout:"inherit",stderr:"inherit",signal:stop.signal});
      assert.equal(await child.exited,0,label+" failed");
      await recheck();
    };
    const verify = ["tools","exec","--light","bun","--",relative(workspace,join(ticket,"stage-pages.ts"))];
    await run([...verify,site,"--verify","--manifest-sha256="+accepted.manifestSha256],"observed site inventory");
    const parent=join(workspace,".cache","f","runs",accepted.source.parentRunId);
    const parentRecordBytes=await readFile(join(parent,"run.json"));
    assert.equal(sha(parentRecordBytes),accepted.source.parentRecordSha256);
    const parentRecord=JSON.parse(parentRecordBytes.toString("utf8"));
    assert.equal(parentRecord.id,accepted.source.parentRunId);
    assert.equal(parentRecord.state,"finished");
    assert.equal(parentRecord.exitCode,0);
    const parentLog=await readFile(join(parent,"output.log"));
    assert.equal(sha(parentLog),accepted.source.parentLogSha256);
    if(r2){
      const log=parentLog.toString("utf8"),cut=requireR2PromotionCutV1(log),link=requireR2OpeningCut(log,accepted.source.descriptorRunId);
      const parentArgs=["repo","tools","exec","--light","bun","--",relative(workspace,join(ticket,"land-r2-publication.ts")),cut.landingRun,cut.cancellationRun,cut.editorRun,cut.lockRun,cut.oldPrepRun,cut.preparationRun,cut.managedRun];
      assert.equal(parentRecord.command,new TextDecoder().decode(Buffer.from(parentArgs.join(" ")).subarray(0,200),{stream:true}));
      assert.deepEqual(link,accepted.openingLink);
      const opening=await verifyOpeningRetirement2LandingV1({workspace,...link,descriptorDigest:accepted.source.sourceSnapshotDigest,signal:stop.signal});
      assert.deepEqual(opening,accepted.openingEvidence);
    }else{
      const link=requireOpeningRetirementReleaseLinkV1(parentLog.toString("utf8"),accepted.source.descriptorRunId);assert.deepEqual(link,accepted.openingLink);
      const opening=await verifyOpeningRetirementLandingV1({workspace,...link,descriptorDigest:accepted.source.sourceSnapshotDigest,signal:stop.signal});assert.deepEqual(opening,accepted.openingEvidence);
    }
    await verifyReleasePinCutV1(workspace,accepted.source,stop.signal,accepted.pins);
    await recheck();
    for (const path of [request,output]) {
      assert(relative(workspace,path).length<=256,path);
      await assert.rejects(lstat(path),{code:"ENOENT"});
    }
    await writeFile(request,JSON.stringify({version:1,site,siteManifestSha256:accepted.manifestSha256,
      snapshotRoot:accepted.source.sourceRoot,snapshotDigest:accepted.source.sourceSnapshotDigest,output,pins:accepted.pins},null,2)+"\n",
      {flag:"wx",mode:0o600,signal:stop.signal});
    await run(["run","@semio-tech/framework-os-dev:plugin-reference","--configuration=release","--exclude-dependencies","--","trinity","--export="+request],"held model and browser module export");
    for (const file of ["component.wasm","sources.json","transpile.json"]) {
      const path=join(output,file);
      assert((await lstat(path)).isFile() && await realpath(path)===path,path);
    }
    const source=accepted.source;
    await run(["tools","exec","--light","bun","--",relative(workspace,join(ticket,"promote-accepted-jack-site.ts")),site,
      join(output,"transpile.json"),join(output,"component.wasm"),source.sourceRoot,join(output,"sources.json"),source.sourceSnapshotDigest,
      join(source.sourceRoot,releaseLsp),target],"fresh Jack browser acceptance and Pages staging");
  } finally {
    process.removeListener("SIGINT",interrupt);
    process.removeListener("SIGTERM",interrupt);
  }
}

if(import.meta.main) await main();
