/** 🧱️ Trusted bootstrap materialized bundle: materializes the selected trusted catalog bundle into a verified directory and reads the current bundle back.
 * @see ../../../../📦️packages/🦀️rust/📜️script.ts
 */
import type {TrustedBootstrapPublishedV1} from "../../🗃️bootstrap-bundle/🟦️.ts";
import { withTrustedCatalogCleanupV1 } from "../../🧹️settlement/🟦️.ts";
import { trustedCargoCompilationPlanV1 } from "../../📦️cargo/🟦️.ts";
import { readCompletedCargoPublicationReferenceV1, type CompletedCargoPublicationReferenceV1 } from "@semio-tech/process/artifacts/native-build/receipt/retention/reference";
import { withTrustedCargoCompilationPacketsV1,type TrustedCargoCompilationViewV1 } from "../../📦️cargo/📥️reading/🟦️.ts";
import {runtimeCargoObservationCurrentV1,inspectRuntimeGraphV1,runtimeActorChildImportV1,runtimeFixturePathV1} from "@semio-tech/repo-lib/inventory";
import {readCheckoutSnapshotRowsV1} from "../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { withRepositoryCacheStoreV1 } from "@semio-tech/repo-lib/storage";
import { withRepositoryArtifactDestinationV1, stageRepositoryArtifacts } from "@semio-tech/repo-lib/artifacts";
import { checkResourceLeaseControl } from "@semio-tech/process/leases";
import { withDescriptorEmitterV1, withDescriptorEmitterTaskV1 } from "@semio-tech/framework-plugin/describe/emitter";
import { type CompilerAdmissionControl } from "@semio-tech/process/compiler-capacity";
import { withRequestedIssuedResourceControlV1 } from "@semio-tech/process/routing";
import { trustedCatalogByteClaimV1, createTrustedCatalogProvenanceDirectoryV1, type ActorProducerV1, type PackageProducerV1, type GenerationProducerV1 } from "../../🟦️.ts";
import { observePhysicalFileV1 } from "@semio-tech/framework-filesystem/observation";
import { buildBudgetMs } from "@semio-tech/process/budget";
import { createHash, randomBytes } from "node:crypto";
import { chmodSync, existsSync, lstatSync, mkdirSync, readFileSync, realpathSync, renameSync, readdirSync, rmSync } from "node:fs";
import { isAbsolute,join,relative,resolve,sep } from "node:path";
import {withActorCargoExpectationV1,runtimeActorCargoSelectionV1} from "../../../🎭️actors/🟦️.ts";
import {trustedCargoActorUnitV1} from "../../📦️cargo/🎯️selection/🟦️.ts";
import {runtimeActorCargoArgumentsV1} from "@semio-tech/repo-lib/inventory";
import * as descriptorOwner from "@semio-tech/framework-plugin/describe/component-build";
import { decodePackValue, packValueToExactJson } from "@semio-tech/framework-os";
import { DOCUMENT_EXECUTION_TARGET_COMPONENT_MAX_BYTES } from "@semio-tech/framework-os/modules/directory/schema/document-open";
import { DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES } from "@semio-tech/framework/directory/schema";
import { produceFreshComponentV1 } from "@semio-tech/framework-plugin/describe/fresh-component";
import { type FreshComponentReceiptV1 } from "@semio-tech/framework-plugin/describe/source-epoch";
import { buildClosedBrowserActorArtifactV1, type ClosedBrowserActorArtifactV1 } from "@semio-tech/framework-plugin/browser-bundle/script";
import { type LocalHubHostV1, withLocalHubHostTaskV1, withRetainedLocalHubSourceV1 } from "../../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { captureTrustedBootstrapCodecsV1, type TrustedBootstrapBundleV1, trustedBootstrapFileObservationControlV1, trustedBootstrapFsyncDirectory, trustedBootstrapGenerationReceipt, trustedBootstrapHubOpenTargetsV1, type TrustedBootstrapMaterializationV1, trustedBootstrapPluginModuleV1, withTrustedBootstrapFontV1, withRetainedHubPluginModuleAssetsV1, trustedBootstrapVerifyGeneration, trustedBootstrapWriteNew, UNLIMITED_TRUSTED_BUILD_DEADLINE_MS } from "../../🗃️bootstrap-bundle/🟦️.ts";
import {withRetainedHubFreshComponentV1} from "../📸️retained-component/🟦️.ts";
import {withRetainedHubClosedBrowserActorV1,withRetainedHubBrowserActorVerificationV1,requireRetainedHubBrowserActorVerificationV1} from "../📸️retained-actor/🟦️.ts";
import {validateAndPublishTrustedCandidate} from "../🟦️.ts";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import { canonicalPhaseJsonV1, runResumablePhasesV1, type PhaseDeclarationV1 } from "../../♻️phase-receipts/🟦️.ts";
import { diskPhaseStoreV1 } from "../../♻️phase-receipts/💾️disk-store/🟦️.ts";
import { phaseRunSummaryV1 } from "../../♻️phase-receipts/🌐️messages/🟦️.ts";
import { sourceClosureDigestV1 } from "../../♻️phase-receipts/🔏️source-closure/🟦️.ts";
import { CATALOG_HUB_PHASE_V1, catalogGenerationIdV1, catalogRetainedGenerationIdV1, catalogPackagePhaseV1, catalogPhaseDeclarationsV1, decodeCatalogPackageStateV1, type CatalogPackagePhaseV1, verifyCatalogPackageFilesV1, witnessCatalogFilesV1, type CatalogPackageStateV1 } from "../../♻️phase-receipts/🧱️trusted-catalog/🟦️.ts";
import { trustedBootstrapBrowserActorV1, type TrustedBootstrapBrowserActorV1, trustedBootstrapClosureEncoding, type TrustedBootstrapCodec, trustedBootstrapDescriptorClaims, type TrustedBootstrapDescriptorClaimsV1, type TrustedBootstrapOpenTargetV1, type TrustedBootstrapPluginModuleRecordV1, trustedBootstrapProfileEncoding, trustedBootstrapResolveClosure, trustedBootstrapTupleOrder } from "../../🧮️bootstrap-claims/🟦️.ts";
import { trustedBootstrapComponentCodecRowsV1, trustedBootstrapDescriptorKindsV1, trustedBootstrapHostedKindsV1, trustedBootstrapLinkedUnownedKindsV1, type TrustedBootstrapPackageSpecV1, trustedBootstrapCommittedClaimsV1, trustedBootstrapPreflightDescriptorsV1, trustedBootstrapResolveLinkedPackagesV1, trustedBootstrapValidateDocumentAuthorityV1, trustedBootstrapProfileIdV1, trustedBootstrapReadRegular } from "../../🧭️bootstrap-selection/🟦️.ts";

/** 🏗️ Produces one immutable closed N-package generation without loading or registering codecs. */

export async function withMaterializedTrustedCatalogBundleV1<T>(host:LocalHubHostV1,phaseControl:CompilerAdmissionControl,selection:readonly TrustedBootstrapPackageSpecV1[],consume:(receipt:TrustedBootstrapMaterializationV1,phase:CompilerAdmissionControl)=>Promise<T>):Promise<T> {
  return withMaterializedTrustedCatalogStrategyV1(host,phaseControl,selection,consume);
}

/** 🔏️ Lends a retained materialization only through its verified publication operation. */
export function withRetainedMaterializedTrustedCatalogBundleV1<T>(host:LocalHubHostV1,phaseControl:CompilerAdmissionControl,selection:readonly TrustedBootstrapPackageSpecV1[],consume:(receipt:TrustedBootstrapMaterializationV1,phase:CompilerAdmissionControl,publish:()=>Promise<TrustedBootstrapPublishedV1>)=>Promise<T>):Promise<T>{
  if(typeof consume!=="function")throw Error("Actual retained catalog publication consumer required");
  return withRetainedMaterializedTrustedCatalogProductionV1(host,phaseControl,selection,(receipt,phase,sourceRoot)=>withRetainedCatalogPublicationV1(host,phase,receipt,sourceRoot,consume));
}

async function withRetainedCatalogPublicationV1<T>(host:LocalHubHostV1,phase:CompilerAdmissionControl,receipt:TrustedBootstrapMaterializationV1,sourceRoot:string,consume:(receipt:TrustedBootstrapMaterializationV1,phase:CompilerAdmissionControl,publish:()=>Promise<TrustedBootstrapPublishedV1>)=>Promise<T>):Promise<T>{
  let live=true,publication:Promise<TrustedBootstrapPublishedV1>|undefined;
  const publish=()=>{if(!live||publication)throw Error("One live retained catalog publication required");let published:TrustedBootstrapPublishedV1|undefined;publication=validateAndPublishTrustedCandidate(host,phase,receipt,undefined,sourceRoot,value=>{published=value;}).then(()=>{if(!published)throw Error("Exact retained publication evidence required");return published;});return publication;};
  try{const result=await consume(receipt,phase,publish);if(!publication)throw Error("Retained catalog publication was not requested");await publication;return result;}
  catch(error){if(publication)try{await publication;}catch(failure){if(failure!==error)throw new AggregateError([error,failure],"Retained catalog publication failed");}throw error;}
  finally{live=false;}
}

type RetainedModuleScopeV1=Parameters<Parameters<typeof withRetainedHubPluginModuleAssetsV1>[2]>;
type RetainedCatalogStrategyV1=Readonly<{sourceRoot:string;module:RetainedModuleScopeV1[0];assets:RetainedModuleScopeV1[1];withActor<T>(bytes:Uint8Array,control:CompilerAdmissionControl,consume:(actor:ClosedBrowserActorArtifactV1)=>Promise<T>):Promise<T>}>;
type RetainedActorVerificationRowV1=Readonly<{observation:Parameters<typeof withRetainedHubBrowserActorVerificationV1>[2];importInterfaces:readonly string[]}>;
async function verifyRetainedCatalogPacketSourcesV1(sourceRoot:string,packets:readonly TrustedCargoCompilationViewV1[]):Promise<void>{
  if(!packets.length)throw Error("Actual retained catalog compiler packets required");
  for(const packet of packets){const origin=packet.index.origin;if(resolve(origin.workspace)!==resolve(sourceRoot)||resolve(origin.cwd)!==resolve(sourceRoot)||resolve(packet.observation.cwd)!==resolve(sourceRoot))throw Error("Exact retained catalog compiler source required");await packet.recheck();if(!await runtimeCargoObservationCurrentV1(packet.observation,{root:sourceRoot,cwd:sourceRoot,outDirectory:"",buildDirectory:origin.buildDirectory,cargoHome:origin.cargoHome,physical:packet.physical}))throw Error("Retained catalog compiler inputs differ from the selected cut");await packet.recheck();}
}
function verifyRetainedCatalogActorGraphV1(sourceRoot:string,generationRoot:string,observationRoot:string,rows:readonly Readonly<{actorPath:string;actorSha256:string;compilerPath:string;compilerSha256:string;inputs:readonly Readonly<{path:string}>[]}>[],snapshotRows:ReadonlyMap<string,string>,check:()=>void):void{
  if(!rows.length)return;const roots=[sourceRoot,generationRoot,observationRoot].map(root=>realpathSync(root)),inside=(root:string,path:string)=>{const part=relative(root,path);return part!==""&&!isAbsolute(part)&&part!==".."&&!part.startsWith(".."+sep);};
  const read=(path:string):string|undefined=>{check();let physical:string;try{physical=realpathSync(resolve(sourceRoot,path));}catch{return;}if(!roots.some(root=>inside(root,physical)))return;const stat=lstatSync(physical);if(!stat.isFile()||stat.isSymbolicLink()||stat.size<1||stat.size>134217728)return;const text=readFileSync(physical,"utf8");if(inside(roots[0]!,physical)&&snapshotRows.get(relative(roots[0]!,physical).split(sep).join("/"))!==createHash("sha256").update(text).digest("hex"))throw Error("Retained actor graph source differs from snapshot receipt");return text;};
  const configText=read("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🔣️.json"),taxonomyText=read("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json");if(!configText||!taxonomyText)throw Error("Retained actor graph configuration required");const config=JSON.parse(configText),taxonomy=JSON.parse(taxonomyText),child=config.actorChildOwner;if(typeof child!=="string"||isAbsolute(child)||child.split(/[\\/]/u).includes(".."))throw Error("Retained actor child source required");
  const fixtureCollections=["fixtures","test-tube-fixtures"].flatMap(id=>["fixtures","examples"].filter(slug=>new RegExp(taxonomy.semanticDirectoryKinds[id].slugPattern,"u").test(slug)).map(slug=>taxonomy.semanticDirectoryKinds[id].emoji+slug)),childSource=read(child);if(!childSource||runtimeFixturePathV1(child,fixtureCollections))throw Error("Retained actor child source required");
  for(const row of rows){check();if(!inside(roots[1]!,realpathSync(row.actorPath))||!inside(roots[2]!,realpathSync(row.compilerPath)))throw Error("Retained actor graph owner escaped");const actor=read(row.actorPath),compiler=read(row.compilerPath),path=(value:string)=>relative(sourceRoot,value).replaceAll("\\","/");if(row.inputs.some(input=>runtimeFixturePathV1(path(realpathSync(input.path)),fixtureCollections))||!actor||!compiler||createHash("sha256").update(actor).digest("hex")!==row.actorSha256||createHash("sha256").update(compiler).digest("hex")!==row.compilerSha256||!runtimeActorChildImportV1(childSource,child,path(row.actorPath),row.actorSha256))throw Error("Exact retained actor graph inputs required");const graph=inspectRuntimeGraphV1([path(row.actorPath),path(row.compilerPath)],{read,fixtureCollections,productionTests:"excluded",workingDirectory:".",checkCancellation:check});if(graph.findings.length)throw Error("Retained actor graph has unresolved edges: "+JSON.stringify(graph.findings));}
}
async function verifyRetainedCatalogPackageSelectionsV1(sourceRoot:string,requests:readonly Readonly<{pluginId:string;cargoPackage:string}>[],receipts:ReadonlyMap<string,FreshComponentReceiptV1>,references:ReadonlyMap<string,readonly CompletedCargoPublicationReferenceV1[]>,packets:readonly TrustedCargoCompilationViewV1[],context:Parameters<typeof withActorCargoExpectationV1>[4]):Promise<void>{
  for(const request of requests){const receipt=receipts.get(request.pluginId),refs=references.get(request.pluginId);if(!receipt||!refs?.length)throw Error("Actual retained package compiler selection required");const selected=refs.map(reference=>{const matches=packets.filter(packet=>JSON.stringify(packet.reference)===JSON.stringify(reference));if(matches.length!==1)throw Error("Exact retained package compiler packet required");return matches[0]!;});let components=0,emitters=0;
    for(const packet of selected){const observation=packet.observation;if(observation.units.some(unit=>unit.message.features.some(feature=>["mutation-testing","artifact-app-testing"].includes(feature))))throw Error("Retained production compiler features required");
      await withActorCargoExpectationV1(sourceRoot,request.cargoPackage,"component",observation,context,async expected=>{if(trustedCargoActorUnitV1(observation,{cargoPackage:request.cargoPackage,componentSha256:receipt.component.sha256,componentByteLength:receipt.component.byteLength},packet.reference,{root:sourceRoot,expected,read:context.read}))components++;});
      await withActorCargoExpectationV1(sourceRoot,descriptorOwner.CRATE_NAME,"descriptor-emitter",observation,context,async expected=>{const binding=packet.reference.originalArtifact;if(packet.reference.kind==="emitter"&&packet.reference.mode===expected.mode&&binding&&resolve(observation.cwd)===resolve(sourceRoot)&&resolve(observation.manifest)===resolve(expected.packageManifest)&&JSON.stringify(observation.args)===JSON.stringify(runtimeActorCargoArgumentsV1(expected))&&observation.units.some(unit=>resolve(unit.message.manifest_path!)===resolve(expected.packageManifest)&&!unit.message.profile.test&&unit.message.target.kind.includes("bin")&&(Bun.TOML.parse(String(context.read(unit.message.manifest_path!)))as{package:{name:string}}).package.name===descriptorOwner.CRATE_NAME&&unit.artifacts.some(artifact=>artifact.path===binding.path&&artifact.sha256===binding.sha256)))emitters++;});
    }if(components!==1||emitters!==1)throw Error("Exact retained package component and emitter selections required");
  }
}
async function withVerifiedRetainedCatalogActorsV1<T>(host:LocalHubHostV1,control:CompilerAdmissionControl,invocation:ScriptInvocation,sourceDigest:string,rows:readonly RetainedActorVerificationRowV1[],consume:(phase:CompilerAdmissionControl)=>Promise<T>):Promise<T>{
  const next=async(index:number,phase:CompilerAdmissionControl):Promise<T>=>{
    if(index===rows.length)return consume(phase);
    const row=rows[index]!;return withRetainedHubBrowserActorVerificationV1(host,phase,row.observation,async(proof,actual)=>{
      const check=()=>{const facts=requireRetainedHubBrowserActorVerificationV1(proof,invocation,actual),admitted=new Set(facts.importInterfaces);if(facts.sourceDigest!==sourceDigest||new Set(row.importInterfaces).size!==row.importInterfaces.length||row.importInterfaces.some(name=>!admitted.has(name)))throw Error("Exact retained catalog actor verification required");};
      check();const result=await next(index+1,actual);check();return result;
    });
  };return next(0,control);
}
export async function withRetainedMaterializedTrustedCatalogProductionV1<T>(host:LocalHubHostV1,phaseControl:CompilerAdmissionControl,selection:readonly TrustedBootstrapPackageSpecV1[],consume:(receipt:TrustedBootstrapMaterializationV1,phase:CompilerAdmissionControl,sourceRoot:string)=>Promise<T>):Promise<T>{
  return withRetainedLocalHubSourceV1(host,phaseControl,source=>withRetainedHubPluginModuleAssetsV1(host,phaseControl,(module,assets)=>{
    if(assets.sourceDigest!==source.digest)throw Error("Exact retained catalog asset source required");
    return withMaterializedTrustedCatalogStrategyV1(host,phaseControl,selection,(receipt,phase)=>consume(receipt,phase,source.root),{sourceRoot:source.root,module,assets,withActor:(bytes,control,body)=>withRetainedHubClosedBrowserActorV1(host,control,bytes,body)});
  }));
}
async function withMaterializedTrustedCatalogStrategyV1<T>(host:LocalHubHostV1,phaseControl:CompilerAdmissionControl,selection:readonly TrustedBootstrapPackageSpecV1[],consume:(receipt:TrustedBootstrapMaterializationV1,phase:CompilerAdmissionControl)=>Promise<T>,retained?:RetainedCatalogStrategyV1):Promise<T> {
  if(typeof consume!=="function")throw Error("Actual retained trusted catalog consumer required");
  selection=Object.freeze(selection.map(spec=>Object.freeze({...spec})));
  return withLocalHubHostTaskV1(host,phaseControl,context=>{
  const {invocation,workspace:repoRoot,dataRoot,binaryPath:hubBinary}=context;
  const sourceRoot=retained?.sourceRoot??repoRoot;
  selection=trustedBootstrapResolveLinkedPackagesV1(sourceRoot, selection);
  const budget=buildBudgetMs(),limit=budget>0?Math.min(budget,UNLIMITED_TRUSTED_BUILD_DEADLINE_MS):UNLIMITED_TRUSTED_BUILD_DEADLINE_MS;
  return withRequestedIssuedResourceControlV1(context.control,limit,async compiler=>{
  trustedBootstrapPreflightDescriptorsV1(sourceRoot, selection);
  const trustedRoot = join(dataRoot, "trusted-catalog");
  mkdirSync(trustedRoot, { recursive: true, mode: 0o700 });
  if (lstatSync(trustedRoot).isSymbolicLink() || !lstatSync(trustedRoot).isDirectory()) throw new Error("trusted catalog root must be a regular private directory");
  if (process.platform !== "win32") chmodSync(trustedRoot, 0o700);
  const nonce = randomBytes(16).toString("hex");
  if (!existsSync(hubBinary) || !lstatSync(hubBinary).isFile()) throw new Error("Actual Host binary required for catalog phases");
  const hostSha256=createHash("sha256").update(readFileSync(hubBinary)).digest("hex");
  const resumeKey = retained?createHash("sha256").update(canonicalPhaseJsonV1({scope:catalogRetainedGenerationIdV1(selection,retained.assets,hostSha256),nonce})).digest("hex"):catalogGenerationIdV1(selection);
  const workRoot = join(trustedRoot, "phase-work", resumeKey.slice(0, 32));
  const buildRoot = join(workRoot, "build");
  const stageRoot = join(workRoot, "staging");
  const observationStage = join(workRoot, "provenance-staging");
  for (const directory of [buildRoot, stageRoot, observationStage]) mkdirSync(directory, { recursive: true, mode: 0o700 });
  const phaseStore = diskPhaseStoreV1(join(trustedRoot, "phase-receipts", resumeKey.slice(0, 32)));
  let settled = false;
  const control={invocation,compiler,diagnosticsRoot:buildRoot,cancelled:()=>compiler.signal.aborted,remainingMs:()=>{const remaining=checkResourceLeaseControl(compiler);if(remaining===null)throw Error("Finite actual catalog compiler phase required");return remaining;},checkpoint:(stage:string,completed:number,total:number)=>{checkResourceLeaseControl(compiler);}};
  const checkBuild = () => {
    checkResourceLeaseControl(control.compiler);
    if (control.cancelled() || control.remainingMs() <= 0) throw new Error("trusted catalog build cancelled");
  };
  const observationControl=trustedBootstrapFileObservationControlV1(control);
  return withTrustedCatalogCleanupV1(async()=>{
    const { codecs: linkedCodecs, gisVersion } = captureTrustedBootstrapCodecsV1(sourceRoot, () => {
      if (control.cancelled() || control.remainingMs() <= 0) throw new Error("trusted codec capture cancelled");
      control.checkpoint("capture-codecs", 0, 8);
    }, selection.map(spec => spec.pluginId));
    const requests = selection.map((spec) => ({ pluginId: spec.pluginId, cargoPackage: spec.cargoPackage, componentPackageId: spec.componentPackageId, outputName: spec.outputName, componentProfile: "release" as const }));
    const receipts = new Map<string, FreshComponentReceiptV1>();
    const compilerInvocations = new Map<string, readonly CompletedCargoPublicationReferenceV1[]>();
    const actorProducers = new Map<string, Omit<ActorProducerV1,"compiler"> & {compilerName:string}>();
    const descriptorClaims = new Map<string, TrustedBootstrapDescriptorClaimsV1>();
    const browserActors = new Map<string, TrustedBootstrapBrowserActorV1>();
    const pluginModules = new Map<string, TrustedBootstrapPluginModuleRecordV1>();
    const descriptorJson = new Map<string, Record<string, any>>();
    const codecs: Record<string, readonly TrustedBootstrapCodec[]> = {};
    const openTargets: TrustedBootstrapOpenTargetV1[] = [];
    const declaredOpenTargets = new Map<string, (codecs: readonly TrustedBootstrapCodec[], unowned: ReadonlySet<string>, unbound: ReadonlySet<string>) => Promise<readonly TrustedBootstrapOpenTargetV1[]>>();
    const unownedKinds = new Map<string, ReadonlySet<string>>();
    const closureInputs = new Map(trustedBootstrapCommittedClaimsV1(sourceRoot, selection).map((row) => [row.spec.pluginId, row] as const));
    const lockfilePath = join(sourceRoot, "Cargo.lock"), optionalSha256 = (path: string) => createHash("sha256").update(existsSync(path) ? readFileSync(path) : "").digest("hex");
    const common = { recipe: "release/model/v1", lockfileSha256: optionalSha256(lockfilePath), toolchain: `rust-toolchain-${optionalSha256(join(sourceRoot, "rust-toolchain.toml"))}`, target: "wasm32-wasip2" };
    const fontSha256=retained?.assets.fontSha256??await withTrustedBootstrapFontV1(repoRoot,invocation,compiler,async(_font,digest)=>digest);
    const packagePhase = (request: (typeof requests)[number]): CatalogPackagePhaseV1 => {
      const spec = selection.find((candidate) => candidate.pluginId === request.pluginId)!, committed = closureInputs.get(request.pluginId)!;
      const stage = join(stageRoot, "packages", request.pluginId), target = join(buildRoot, `${request.pluginId}-target`);
      return {
        pluginId: request.pluginId,
        dependencies: committed.claims.directDependencies.map((dependency) => dependency.pluginId),
        inputHashes: [fontSha256,sourceClosureDigestV1(sourceRoot, join(committed.cratePath, "Cargo.toml"), "Cargo.lock", checkBuild).digest, optionalSha256(join(sourceRoot, committed.cratePath, "..", "..", "🛂️.descriptor.semio")), optionalSha256(join(sourceRoot, "bun.lock")), createHash("sha256").update(canonicalPhaseJsonV1({ spec, codecs: spec.linkedCodecRegistry ? linkedCodecs[request.pluginId] ?? [] : [] })).digest("hex")],
        features: [],
        verify: async (state) => {
          const reason = verifyCatalogPackageFilesV1(stageRoot, state), compiler = (state.parts.actorProducer as { compilerName?: string } | null)?.compilerName;
          return reason ?? (compiler && !existsSync(join(observationStage, "compilers", compiler)) ? "missing-output" : null);
        },
        run: async (prerequisites) => {
          checkBuild();
      rmSync(target, { recursive: true, force: true });
      rmSync(stage, { recursive: true, force: true });
      for (const directory of [target, stage]) mkdirSync(directory, { recursive: true, mode: 0o700 });
      for (const dependency of prerequisites.values()) codecs[dependency.pluginId] = dependency.parts.codecs as readonly TrustedBootstrapCodec[];
      let derivedActor: ClosedBrowserActorArtifactV1 | undefined;
      try {
        const derive=async(lease:Parameters<Parameters<typeof produceFreshComponentV1>[4]>[0],evidence:Parameters<Parameters<typeof produceFreshComponentV1>[4]>[1])=>lease.consume(async component=>{
          const digest=createHash("sha256").update(component).digest("hex"),retained:CompletedCargoPublicationReferenceV1[]=[];
          for(const row of evidence.observations)await evidence.withCompilation(row.kind,row.pass,async view=>{
            if(view.observationSha256!==row.sha256||createHash("sha256").update(row.bytes).digest("hex")!==row.sha256||view.observation!==new TextDecoder("utf-8",{fatal:true}).decode(row.bytes))throw Error("Exact unchanged completed compiler observation required");
            const index=view.files.get("index.json"),receipt=view.files.get("receipt.json");if(!index||!receipt||receipt.sha256!==view.observationSha256)throw Error("Complete original compiler packet required");
            const reference=readCompletedCargoPublicationReferenceV1({version:1,mode:view.origin.mode,kind:row.kind,pass:row.pass,receiptSha256:receipt.sha256,indexSha256:index.sha256,originalArtifact:row.originalArtifact});
            await view.recheck();
            await withRepositoryCacheStoreV1(repoRoot,"products",invocation,view.control,(store,phase)=>{const plan=trustedCargoCompilationPlanV1(store.root,reference);return withRepositoryArtifactDestinationV1({workspace:repoRoot,invocation,storage:store.storage,control:store.control,phaseControl:phase,directory:plan.path},destination=>stageRepositoryArtifacts(destination,plan.owner,new Map([...view.files].map(([name,file])=>[name,file.path]))));});
            await view.recheck();retained.push(reference);
          });
          if(retained.filter(row=>row.kind==="component"&&row.originalArtifact?.sha256===digest).length!==1||retained.filter(row=>row.kind==="emitter"&&row.originalArtifact!==null).length!==1)throw Error("One actual bound component and emitter completion required");
          compilerInvocations.set(request.pluginId,Object.freeze(retained));return digest;
        });
        const finish=async({receipt,derived:componentSha256}:Readonly<{receipt:FreshComponentReceiptV1;derived:string}>,retainedEmitter?:Parameters<Parameters<typeof withRetainedHubFreshComponentV1>[6]>[1])=>{
        if(retained&&!retainedEmitter)throw Error("Actual retained component emitter required");
        if (componentSha256 !== receipt.component.sha256 || (derivedActor && derivedActor.componentSha256 !== componentSha256)) throw new Error(`fresh ${request.pluginId} derivation differs from its verified component`);
        if (receipt.pluginId !== request.pluginId || receipt.packageId !== request.componentPackageId) throw new Error(`fresh ${request.pluginId} receipt identity changed after production`);
        const descriptor = trustedBootstrapReadRegular(join(stage, "descriptor.semio"), DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES, "fresh compiled descriptor protocol", checkBuild);
        try {
          if (descriptor.byteLength !== receipt.descriptor.byteLength || createHash("sha256").update(descriptor).digest("hex") !== receipt.descriptor.sha256) throw new Error("fresh descriptor protocol bytes differ from the producer receipt");
          descriptorClaims.set(request.pluginId, trustedBootstrapDescriptorClaims(descriptor));
          descriptorJson.set(request.pluginId, packValueToExactJson(decodePackValue(descriptor)) as Record<string, any>);
          const descriptorCopy = Uint8Array.from(descriptor);
          declaredOpenTargets.set(request.pluginId, async (rows, unowned, unbound) => {
            try {
              return await trustedBootstrapHubOpenTargetsV1(host,control.compiler,request.pluginId,descriptorCopy,rows,unowned,unbound);
            } finally {
              descriptorCopy.fill(0);
            }
          });
        } finally {
          descriptor.fill(0);
        }
        const manifestKinds = trustedBootstrapDescriptorKindsV1(descriptorJson.get(request.pluginId)!).map((kind) => [String(kind.id), String(kind.schema)] as const);
        const hostedPairs = (descriptorJson.get(request.pluginId)!.manifest?.hostedArtifactKinds ?? []) as readonly unknown[];
        if (spec.linkedCodecRegistry) {
          const linked = linkedCodecs[request.pluginId];
          if (!linked || linked.length === 0) throw new Error(`trusted codec capture carries no linked closure for ${request.pluginId}`);
          codecs[request.pluginId] = linked;
          unownedKinds.set(request.pluginId, trustedBootstrapLinkedUnownedKindsV1(manifestKinds, linked));
        } else if (manifestKinds.length === 0 && (hostedPairs.length > 0 || !spec.opensDocuments)) {
          codecs[request.pluginId] = [];
          unownedKinds.set(request.pluginId, new Set());
        } else {
          const answer=async(tool:NonNullable<typeof retainedEmitter>)=>{const result=await trustedBootstrapComponentCodecRowsV1(invocation,tool.control,sourceRoot,tool.path,join(stage,"component.wasm"),join(target,"component-codecs.json"),manifestKinds);await tool.recheck();return result;};
          const answered=retainedEmitter?await answer(retainedEmitter):await withDescriptorEmitterV1(repoRoot,invocation,control.compiler,emitter=>withDescriptorEmitterTaskV1(emitter,invocation,answer));
          codecs[request.pluginId] = answered.rows;
          unownedKinds.set(request.pluginId, answered.unowned);
        }
        const hostedKinds = trustedBootstrapHostedKindsV1(request.pluginId, descriptorJson.get(request.pluginId)!, codecs);
        if (manifestKinds.length === 0 && !spec.linkedCodecRegistry) unownedKinds.set(request.pluginId, hostedKinds.unowned);
        const openTargetsForPackage=declaredOpenTargets.get(request.pluginId);if(!openTargetsForPackage)throw Error("Actual retained descriptor answer required");
        for(const declared of await openTargetsForPackage([...codecs[request.pluginId]!,...hostedKinds.rows],unownedKinds.get(request.pluginId)??new Set(),hostedKinds.unbound))openTargets.push(declared);
        const pluginOpensDocuments = openTargets.some((declared) => declared.pluginId === request.pluginId);
        trustedBootstrapValidateDocumentAuthorityV1(request.pluginId, spec.opensDocuments, codecs[request.pluginId]!.length, pluginOpensDocuments);
        const completeActor=async(result?:ClosedBrowserActorArtifactV1)=>{
        derivedActor=result;
        if (derivedActor&&derivedActor.componentSha256 !== componentSha256) throw new Error(`fresh ${request.pluginId} closed actor source differs from its verified component`);
        const actor = trustedBootstrapBrowserActorV1(
          derivedActor
            ? {
                kind: "closed-browser-actor",
                schema: derivedActor.schema,
                codegenPolicy: derivedActor.codegenPolicy,
                sha256: derivedActor.sha256,
                sourceComponentSha256: componentSha256,
                sourceDescriptorByteSha256: receipt.descriptor.sha256,
                policySha256: derivedActor.policySha256,
                importInterfaces: derivedActor.importInterfaces,
                byteLength: derivedActor.byteLength,
                path: `packages/${request.pluginId}/browser/closed-actor.mjs`,
              }
            : { kind: "none" },
          { componentSha256, descriptorByteSha256: receipt.descriptor.sha256 },
          pluginOpensDocuments ? "wasm" : "react",
        );
        if (derivedActor) {
          mkdirSync(join(stage, "browser"), { mode: 0o700 });
          trustedBootstrapWriteNew(join(stage, "browser", "closed-actor.mjs"), derivedActor.bytes, checkBuild);
          trustedBootstrapFsyncDirectory(join(stage, "browser"));
          const compilerName = derivedActor.producer.compiler.sha256 + ".mjs";
          const compilerRoot = join(observationStage, "compilers"); mkdirSync(compilerRoot, {recursive:true,mode:0o700});
          const compilerPath = join(compilerRoot,compilerName);
          if (!existsSync(compilerPath)) trustedBootstrapWriteNew(compilerPath,derivedActor.producer.compiler.bytes,checkBuild);
          const compilerClaim = await observePhysicalFileV1(compilerPath,observationControl);
          if (compilerClaim.sha256 !== derivedActor.producer.compiler.sha256 || compilerClaim.byteLength !== derivedActor.producer.compiler.byteLength) throw new Error("trusted actor retained compiler changed");
          actorProducers.set(request.pluginId,{schema:"semio.os.closed-browser-actor-producer/v1",actor:await trustedCatalogByteClaimV1(stageRoot,join(stage,"browser","closed-actor.mjs"),observationControl),component:await trustedCatalogByteClaimV1(stageRoot,join(stage,"component.wasm"),observationControl),descriptor:await trustedCatalogByteClaimV1(stageRoot,join(stage,"descriptor.semio"),observationControl),policyCanonical:derivedActor.policyCanonical,policySha256:derivedActor.policySha256,runtime:derivedActor.producer.runtime,inputs:derivedActor.producer.inputs,compilerName});

        }
        browserActors.set(request.pluginId, actor);
        pluginModules.set(request.pluginId, retained?await retained.module(request,stage,stageRoot,target,receipt,control,checkBuild):await trustedBootstrapPluginModuleV1(repoRoot, request, stage, stageRoot, target, receipt, control, checkBuild, fontSha256));
        receipts.set(request.pluginId, receipt);
        const moduleBlobs = (JSON.parse(readFileSync(join(stage, "plugin-module.json"), "utf8")).files as readonly { sha256: string }[]).map((file) => file.sha256);
        const files = witnessCatalogFilesV1(stageRoot, [`packages/${request.pluginId}/component.wasm`, `packages/${request.pluginId}/descriptor.semio`, `packages/${request.pluginId}/plugin-module.json`, ...(derivedActor ? [`packages/${request.pluginId}/browser/closed-actor.mjs`] : []), ...moduleBlobs.map((sha256) => `plugin-modules/${sha256}`)]);
        return { schema: "semio.hub.catalog-package-state/v1" as const, pluginId: request.pluginId, parts: { receipt, compilerInvocations: compilerInvocations.get(request.pluginId)!, actorProducer: actorProducers.get(request.pluginId) ?? null, browserActor: actor, pluginModule: pluginModules.get(request.pluginId)!, codecs: codecs[request.pluginId]!, openTargets: openTargets.filter((declared) => declared.pluginId === request.pluginId), moduleBlobs }, files };
        };
        if(!pluginOpensDocuments)return completeActor();
        const componentBytes=trustedBootstrapReadRegular(join(stage,"component.wasm"),DOCUMENT_EXECUTION_TARGET_COMPONENT_MAX_BYTES,`fresh ${request.pluginId} component for closed actor`,checkBuild);
        try{
          if(retained)return await retained.withActor(componentBytes,control.compiler,completeActor);
          return await completeActor(await buildClosedBrowserActorArtifactV1(componentBytes,invocation,control.compiler,{cancelled:()=>control.cancelled()||control.remainingMs()<=0,progress:(phase,completed,total)=>control.checkpoint(`actor-${phase}`,completed,total)}));
        }finally{componentBytes.fill(0);}
        };
        if(retained)return await withRetainedHubFreshComponentV1(host,control.compiler,request,stage,control,derive,(produced,tool)=>finish(produced,tool));
        return await finish(await produceFreshComponentV1(repoRoot,request,stage,control,derive));
      } finally {
        derivedActor?.bytes.fill(0);
        derivedActor?.producer.compiler.bytes.fill(0);
      }
        },
      };
    };
    const packages = requests.map(packagePhase);
    const hubPhase: PhaseDeclarationV1 = {
      phase: CATALOG_HUB_PHASE_V1, needs: [], inputHashes: [sourceClosureDigestV1(sourceRoot, "🌎️hub/📦️packages/🦀️rust/Cargo.toml", "Cargo.lock", checkBuild).digest], features: [], ...common, target: `${process.platform}-${process.arch}`,
      verify: async (output) => { const witness = JSON.parse(new TextDecoder().decode(output)) as { sha256: string }; return !existsSync(hubBinary) ? "missing-output" : optionalSha256(hubBinary) === witness.sha256 ? null : "output-witness-mismatch"; },
      run: async () => new TextEncoder().encode(canonicalPhaseJsonV1({ schema: "semio.hub.hub-build/v1", sha256: optionalSha256(hubBinary) })),
    };
    const declarations: readonly PhaseDeclarationV1[] = [hubPhase, ...catalogPhaseDeclarationsV1(common, packages, hostSha256)];
    let produced: { value: T } | undefined;
    const resume = await runResumablePhasesV1(phaseStore, resumeKey, declarations, async (_receiptIds, outputs) => {
    if (!existsSync(hubBinary) || optionalSha256(hubBinary) !== hostSha256) throw new Error("Host binary changed during catalog phases");
    const states = new Map(selection.map((spec) => [spec.pluginId, decodeCatalogPackageStateV1(outputs.get(catalogPackagePhaseV1(spec.pluginId))!)] as const));
    for (const map of [receipts, compilerInvocations, actorProducers, descriptorClaims, browserActors, pluginModules, descriptorJson, unownedKinds] as readonly Map<string, unknown>[]) map.clear();
    openTargets.length = 0;
    for (const key of Object.keys(codecs)) delete codecs[key];
    const referencedBlobs = new Set<string>();
    for (const spec of selection) {
      const parts = states.get(spec.pluginId)!.parts as Record<string, any>;
      receipts.set(spec.pluginId, parts.receipt);
      compilerInvocations.set(spec.pluginId, Object.freeze((parts.compilerInvocations as readonly unknown[]).map((row) => readCompletedCargoPublicationReferenceV1(row))));
      if (parts.actorProducer) actorProducers.set(spec.pluginId, parts.actorProducer);
      browserActors.set(spec.pluginId, parts.browserActor);
      pluginModules.set(spec.pluginId, parts.pluginModule);
      codecs[spec.pluginId] = parts.codecs;
      for (const declared of parts.openTargets as readonly TrustedBootstrapOpenTargetV1[]) openTargets.push(declared);
      for (const sha256 of parts.moduleBlobs as readonly string[]) referencedBlobs.add(sha256);
      const descriptor = trustedBootstrapReadRegular(join(stageRoot, "packages", spec.pluginId, "descriptor.semio"), DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES, "retained compiled descriptor protocol", checkBuild);
      try { descriptorClaims.set(spec.pluginId, trustedBootstrapDescriptorClaims(descriptor)); } finally { descriptor.fill(0); }
    }
    for (const name of existsSync(join(stageRoot, "plugin-modules")) ? readdirSync(join(stageRoot, "plugin-modules")) : []) if (!referencedBlobs.has(name)) rmSync(join(stageRoot, "plugin-modules", name), { force: true });
    rmSync(join(stageRoot, "trusted-catalog.json"), { force: true });
    const gis = receipts.get("gis");
    if (gis && gis.version !== gisVersion) throw new Error("fresh GIS component version differs from captured native codecs");
    for (const spec of selection) {
      const rows = codecs[spec.pluginId] ?? [];
      trustedBootstrapValidateDocumentAuthorityV1(spec.pluginId, spec.opensDocuments, rows.length, openTargets.some((target) => target.pluginId === spec.pluginId));
    }
    const selectedClosure = selection
      .map((spec) => ({ pluginId: spec.pluginId, packageId: spec.componentPackageId, version: receipts.get(spec.pluginId)!.version }))
      .sort((left, right) => trustedBootstrapTupleOrder([left.pluginId, left.packageId, left.version], [right.pluginId, right.packageId, right.version]));
    const dependencies = trustedBootstrapResolveClosure(trustedBootstrapProfileIdV1(selection), descriptorClaims, selectedClosure);
    const packageSummary = selectedClosure.map((identity) => {
      const receipt = receipts.get(identity.pluginId)!;
      return {
        pluginId: identity.pluginId,
        packageId: identity.packageId,
        version: identity.version,
        role: "plugin",
        componentSha256: receipt.component.sha256,
        componentBlake3: receipt.component.blake3,
        descriptorSha256: receipt.descriptor.sha256,
        receipt: receipt.componentReceipt,
        dependencies: dependencies.get(identity.pluginId)!,
        executionProtocol: descriptorClaims.get(identity.pluginId)!.executionProtocol,
        browserActor: browserActors.get(identity.pluginId)!,
        pluginModule: pluginModules.get(identity.pluginId)!,
        codecCount: codecs[identity.pluginId]!.length,
        targetCount: openTargets.filter((declared) => declared.pluginId === identity.pluginId).length,
      };
    });
    const profileSummary = { id: trustedBootstrapProfileIdV1(selection), selectedClosure, packages: packageSummary, openTargets };
    const selectedClosureSha256 = createHash("sha256").update(trustedBootstrapClosureEncoding(profileSummary)).digest("hex");
    const generationId = createHash("sha256").update(trustedBootstrapProfileEncoding(profileSummary, codecs)).digest("hex");
    const file = (plugin: string, receipt: FreshComponentReceiptV1) => ({
      pluginId: plugin,
      packageId: receipt.packageId,
      version: receipt.version,
      role: "plugin",
      dependencies: dependencies.get(plugin)!,
      component: { path: `packages/${plugin}/component.wasm`, byteLength: receipt.component.byteLength, sha256: receipt.component.sha256, blake3: receipt.component.blake3 },
      descriptor: { path: `packages/${plugin}/descriptor.semio`, byteLength: receipt.descriptor.byteLength, sha256: receipt.descriptor.sha256 },
      receipt: receipt.componentReceipt,
      executionProtocol: descriptorClaims.get(plugin)!.executionProtocol,
      browserActor: browserActors.get(plugin)!,
      pluginModule: pluginModules.get(plugin)!,
      nativeCodecs: codecs[plugin],
      openTargets: openTargets.filter((declared) => declared.pluginId === plugin).map(({ pluginId: _owner, ...target }) => target),
    });
    const bundle = {
      schemaVersion: 4,
      profiles: [
        {
          id: profileSummary.id,
          selectedClosure,
          selectedClosureSha256,
          openTargets: openTargets.map(({ pluginId: owner, ...target }) => ({ package: selectedClosure.find((identity) => identity.pluginId === owner)!, target })),
          generationId,
        },
      ],
      packages: selectedClosure.map((identity) => file(identity.pluginId, receipts.get(identity.pluginId)!)),
    };
    const bundleBytes = Buffer.from(`${JSON.stringify(bundle)}\n`, "utf8");
    if (bundleBytes.byteLength > 4 * 1024 * 1024) throw new Error("trusted catalog bundle exceeds 4 MiB");
    const bundlePath = join(stageRoot, "trusted-catalog.json");
    trustedBootstrapWriteNew(bundlePath, bundleBytes, checkBuild);
    for (const identity of selectedClosure) trustedBootstrapFsyncDirectory(join(stageRoot, "packages", identity.pluginId));
    trustedBootstrapFsyncDirectory(join(stageRoot, "packages"));
    trustedBootstrapFsyncDirectory(join(stageRoot, "plugin-modules"));
    trustedBootstrapFsyncDirectory(stageRoot);
    if (control.cancelled() || control.remainingMs() <= 0) throw new Error("trusted catalog bootstrap cancelled before publication");
    const references=[...compilerInvocations.values()].flat();
    produced={value:await withTrustedCargoCompilationPacketsV1(repoRoot,invocation,control.compiler,references,observationControl,dataRoot,async(packets,actualPhase)=>{
    for(const request of requests){const rows=compilerInvocations.get(request.pluginId);const receipt=receipts.get(request.pluginId);if(!rows||!receipt||rows.filter(row=>row.kind==="component"&&row.originalArtifact?.sha256===receipt.component.sha256).length!==1)throw Error("Exact actual model compiler binding required before adoption");}
    const generations = join(trustedRoot, "generations");
    mkdirSync(generations, { recursive: true, mode: 0o700 });
    if (lstatSync(generations).isSymbolicLink() || !lstatSync(generations).isDirectory()) throw new Error("trusted generations root must be a regular directory");
    const generationRoot = join(generations, generationId);
    const checkGeneration = () => {
      checkBuild();
      if (control.cancelled() || control.remainingMs() <= 0) throw new Error("trusted catalog generation cancelled before publication");
      control.checkpoint("verify-generation", 8, 8);
    };
    if (existsSync(generationRoot)) {
      trustedBootstrapVerifyGeneration(
        generationRoot,
        bundleBytes,
        new Map(bundle.packages.map((record) => [record.pluginId, trustedBootstrapGenerationReceipt(record)])),
        checkGeneration,
      );
      rmSync(stageRoot, { recursive: true, force: true });
    } else {
      trustedBootstrapVerifyGeneration(stageRoot, bundleBytes, new Map(bundle.packages.map((record) => [record.pluginId, trustedBootstrapGenerationReceipt(record)])), checkGeneration);
      renameSync(stageRoot, generationRoot);
      trustedBootstrapFsyncDirectory(generations);
    }
    const bundleSha256 = createHash("sha256").update(bundleBytes).digest("hex");
    const observationParent = join(trustedRoot,"provenance","generations",generationId); createTrustedCatalogProvenanceDirectoryV1(dataRoot,observationParent);
    const observationRoot = join(observationParent,nonce); renameSync(observationStage,observationRoot);
    const packageProducers: PackageProducerV1[] = [],actorVerifications:RetainedActorVerificationRowV1[]=[],actorGraphs:{actorPath:string;actorSha256:string;compilerPath:string;compilerSha256:string;inputs:readonly Readonly<{path:string}>[]}[]=[];
    for(const identity of selectedClosure){
      const request=requests.find(row=>row.pluginId===identity.pluginId)!,target=join(buildRoot,`${identity.pluginId}-target`),packageRoot=join(generationRoot,"packages",identity.pluginId),metadataRoot=join(observationRoot,"packages",identity.pluginId);
      const invocations=compilerInvocations.get(identity.pluginId);if(!invocations?.length)throw Error("Captured actual compiler observations required");
      const cargoInvocations=invocations;
      let browserActor: PackageProducerV1["browserActor"] = null;
      const actor=actorProducers.get(identity.pluginId);
      if(actor){const {compilerName,...record}=actor;const actorRecord:ActorProducerV1={...record,compiler:await observePhysicalFileV1(join(observationRoot,"compilers",compilerName),observationControl)};const selected=browserActors.get(identity.pluginId);if(!selected||selected.kind!=="closed-browser-actor")throw Error("Exact retained actor package required");actorVerifications.push({observation:{policyCanonical:actorRecord.policyCanonical,policySha256:actorRecord.policySha256,runtime:actorRecord.runtime,compiler:actorRecord.compiler,inputs:actorRecord.inputs},importInterfaces:selected.importInterfaces});actorGraphs.push({actorPath:join(generationRoot,actorRecord.actor.relativePath),actorSha256:actorRecord.actor.sha256,compilerPath:actorRecord.compiler.path,compilerSha256:actorRecord.compiler.sha256,inputs:actorRecord.inputs});const actorPath=join(metadataRoot,"browser-producer.json");trustedBootstrapWriteNew(actorPath,Buffer.from(JSON.stringify(actorRecord)+"\n"),checkBuild);browserActor=await observePhysicalFileV1(actorPath,observationControl);}
      packageProducers.push({pluginId:identity.pluginId,packageId:identity.packageId,cargoPackage:request.cargoPackage,component:await trustedCatalogByteClaimV1(generationRoot,join(packageRoot,"component.wasm"),observationControl),descriptor:await trustedCatalogByteClaimV1(generationRoot,join(packageRoot,"descriptor.semio"),observationControl),cargoInvocations,browserActor});
    }
    const producer:GenerationProducerV1={schema:"semio.hub.trusted-catalog-producer/v1",profileId:profileSummary.id,generationId,bundle:await trustedCatalogByteClaimV1(generationRoot,join(generationRoot,"trusted-catalog.json"),observationControl),packages:packageProducers};
    const producerPath=join(observationRoot,"producer.json");trustedBootstrapWriteNew(producerPath,Buffer.from(JSON.stringify(producer)+"\n"),checkBuild);trustedBootstrapFsyncDirectory(observationRoot);
    const materialized={ profileId: profileSummary.id, generationId, bundleSha256, bundlePath: join(generationRoot, "trusted-catalog.json"), producerPath };
    for(const packet of packets)await packet.recheck();
    const retainedRows=retained?await readCheckoutSnapshotRowsV1(sourceRoot):undefined;
    const verifyRetained=async()=>{
      await verifyRetainedCatalogPacketSourcesV1(sourceRoot,packets);const root=realpathSync(sourceRoot),read=(path:string):string|undefined=>{try{const physical=realpathSync(resolve(root,path)),part=relative(root,physical);if(!part||isAbsolute(part)||part===".."||part.startsWith(".."+sep))throw Error("Retained catalog package source escaped");return readFileSync(physical,"utf8");}catch{return undefined;}};
      await verifyRetainedCatalogPackageSelectionsV1(sourceRoot,requests,receipts,compilerInvocations,packets,{phaseControl:actualPhase,read,selectArguments:runtimeActorCargoSelectionV1(sourceRoot,checkBuild,observationControl)});
      if(!retainedRows)throw Error("Actual retained catalog source rows required");verifyRetainedCatalogActorGraphV1(sourceRoot,generationRoot,observationRoot,actorGraphs,retainedRows,checkBuild);
    };
    if(retained)await verifyRetained();
    const result=retained?await withVerifiedRetainedCatalogActorsV1(host,actualPhase,invocation,retained.assets.sourceDigest,actorVerifications,phase=>consume(materialized,phase)):await consume(materialized,actualPhase);
    if(retained)await verifyRetained();
    for(const packet of packets)await packet.recheck();
    return result;
    },resolve(sourceRoot))};
    },{cancelled:()=>control.cancelled()||control.remainingMs()<=0,progress:(phase,completed,total,outcome)=>control.checkpoint(`phase-${outcome}-${phase}`,completed,total)});
    console.log(`trusted-catalog-resume: ${phaseRunSummaryV1("en",resume)} / ${phaseRunSummaryV1("de",resume)}`);
    if(!produced)throw Error("Actual trusted catalog consumer did not settle");
    settled=true;
    return produced.value;
  },[()=>{if(!settled)return;rmSync(workRoot,{recursive:true,force:true});phaseStore.discard();}]);
  });
  });
}

/** 🧿️ Rebinds captured rotation bytes to the already retained current receipt before decoding. */
export function trustedBootstrapReadCurrentBundle(current: TrustedBootstrapBundleV1, check: () => void): Record<string, any> {
  const bytes = trustedBootstrapReadRegular(current.bundlePath, 4 * 1024 * 1024, "trusted rotation source bundle", check);
  try {
    if (createHash("sha256").update(bytes).digest("hex") !== current.bundleSha256) throw new Error("trusted rotation source bundle differs from its retained digest");
    const bundle = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
    if (bundle.schemaVersion !== 4 || bundle.profiles?.length !== 1 || !Array.isArray(bundle.packages) || bundle.packages.length === 0 || bundle.profiles[0]?.id !== current.profileId || bundle.profiles[0]?.generationId !== current.generationId)
      throw new Error("trusted rotation source differs from the exact retained profile generation");
    return bundle;
  } finally {
    bytes.fill(0);
  }
}
