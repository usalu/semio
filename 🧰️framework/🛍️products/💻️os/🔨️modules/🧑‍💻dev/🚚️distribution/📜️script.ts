#!/usr/bin/env repo
import type {PinnedLocalSiteSourceV1} from "../../🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts";
import {localBrowserBundleSelectionV1} from "../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️browser/🟦️.ts";
import {nativeBrowserSiteSelectionV1} from "../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🧭️selection/🟦️.ts";
import type {NativeSiteGenerationsV1} from "../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🟦️.ts";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import {writeOwnedCommandOutputV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import {distributionArtifactInputsV1} from "./🧩️engines/🟦️.ts";
import {browserArtifactRecordV1} from "./🧾️browser-artifact/🟦️.ts";
import {siteShellEnvironmentV1} from "./🐚️shell-environment/🟦️.ts";
import {linkDistributionEntry} from "./🔗️linkage/🟦️.ts";
import {readRepositoryArtifactGroupRequestsV1,type RepositoryArtifactRequestV1,type PublishedArtifactGenerationV1} from "@semio-tech/repo-lib/artifacts";
import { repositoryCachePartitionRootV1 } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import type {PublishedArtifactProofV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import type {LocalSiteBrowserCoreV1} from "../../🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts";
import type {LocalSiteStartupRowV1} from "../../🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🚀️startup/🟦️.ts";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import { readBuildMode } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { receiveScriptProcessInvocation } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { loadDevContribution, resolveDevContributionFile } from "../🧩️contribution/📥️loading/🟦️.ts";
import { frameworkOsLockedPrefsEnv, buildViteArtifact } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎮️playground/🟦️.ts";
import { readFileSync } from "node:fs";
import { join, resolve, relative } from "node:path";
import { checkScriptInvocation, Script, ScriptRouter } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { productionBrowserInputHash } from "./⚙️inputs/🟦️.ts";
import { isMainModuleV1 } from "../../../../../🔨️modules/⚙️runtime/🏁️main/🟦️.ts";

/** 🔏️ Supplies the build tool with output-affecting environment and ignored configuration bytes. */
class InputsScript extends Script {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("Production browser input hashing accepts no arguments");
    console.log(await productionBrowserInputHash(resolve(import.meta.dirname, "..")));
  }
}

/** 🏁️ Completes the selected mode after the build tool satisfies its browser build prerequisites. */
class CompleteScript extends Script {
  run(args: string[]): void {
    if (args.length) throw new Error("Distribution completion accepts no arguments");
    const mode = readBuildMode(process.env.SEMIO_BUILD_MODE);
    checkScriptInvocation(this.invocation);
    console.log(`Browser distribution complete: ${mode}`);
  }
}

/** 🧭️ Validates the variant and profile against the actual Original. */
export function distributionSelectionV1(args: readonly string[], actual: string, workspaceMatches: boolean): Readonly<{ variant: string; renderer: "react"; profile: "prototype" | "release" }> {
  const [variant, renderer, profile] = args;
  if (args.length !== 3 || !variant || renderer !== "react" || (profile !== "prototype" && profile !== "release") || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(variant) || !workspaceMatches || actual !== profile) throw new Error("build <variant> react <prototype|release> matching the Original");
  return { variant, renderer, profile };
}

/** 🌐️ Selects static-safe output and compressed components for a declared or explicitly requested site. */
export function distributionStaticSiteV1(site: unknown, requested?: string, localBundle = false): "1" | undefined {
  return !localBundle && (site !== undefined || requested === "1") ? "1" : undefined;
}

/** 🔐️ Selects held browser proof only for the exact prepared bundle Original and component snapshot. */
export function preparedLocalBundleProofV1(original:readonly string[],variant:string,snapshot:string|undefined):boolean{
 return snapshot!==undefined&&original[0]==="repo"&&localBrowserBundleSelectionV1(original.slice(1))?.variant===variant;
}

/** 📋️ Routes a live native publication proof or captures the ordinary release generation. */
export function distributionPublicationObserverV1(mode:"prototype"|"release",localSite:boolean,localBundle:boolean,onPublished:((proof:PublishedArtifactProofV1)=>PromiseLike<void>)|undefined,onRelease:(generation:PublishedArtifactGenerationV1)=>void):((generation:PublishedArtifactGenerationV1,proof:PublishedArtifactProofV1)=>Promise<void>)|undefined{
 if(mode!=="release"||localBundle)return undefined;
 if(localSite)return onPublished?async(_generation,proof)=>{await onPublished(proof);}:undefined;
 return async(generation)=>{onRelease(generation);};
}

type NativeDistributionReceiptsV1=Readonly<{generations:NativeSiteGenerationsV1;support:NativeSiteGenerationsV1;pinned?:PinnedLocalSiteSourceV1;onPublished?:(proof:PublishedArtifactProofV1)=>PromiseLike<void>;onCores?:(cores:readonly LocalSiteBrowserCoreV1[],startup:readonly LocalSiteStartupRowV1[])=>void}>;

type AdditionalSiteInputsV1=(control:ResourceLeaseControl,requests:readonly RepositoryArtifactRequestV1[],body:(control:ResourceLeaseControl,recheck:()=>Promise<void>)=>Promise<void>)=>Promise<void>;

type DistributionRowV1=Readonly<{variant:string;brand?:string;devContribution?:string}>;

async function distributionContextV1(invocation:ScriptInvocation,args:readonly string[],local:boolean,selectedCatalog?:string){
 const workspace=findWorkspaceRoot(),root=resolve(import.meta.dirname,"..");
 const {readNativeCallerAuthorityV1,sameCallerCheckoutV1}=await import("../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts");
 const authority=readNativeCallerAuthorityV1(invocation.capabilities);
 const selection=distributionSelectionV1(args,authority.original.buildMode,sameCallerCheckoutV1(authority.original,workspace));
 const originalArgs="arguments" in authority.original ? authority.original.arguments ?? [] : [];
 const nativeSite=nativeBrowserSiteSelectionV1(originalArgs);
 if(nativeSite&&(!local||nativeSite.variant!==selection.variant))throw Error("Exact native local-site selection required");
 if(process.env.SEMIO_LOCAL_SITE!==undefined)throw Error("Local-site mode is owned by its named distribution command");
 const products=repositoryCachePartitionRootV1(workspace,"products");
 let catalogRoot=selectedCatalog??process.env.SEMIO_PLUGIN_CATALOG;
 if(local){
  const {localSiteCatalogRootV1}=await import("./🌐️static-site/🧭️selection/🟦️.ts");
  catalogRoot=localSiteCatalogRootV1(products,selection.variant,selection.renderer,selection.profile,catalogRoot,process.env.S_HUB_URL,nativeSite?"native":"provided");
 }
 const preparedProof=local&&preparedLocalBundleProofV1(originalArgs,selection.variant,process.env.SEMIO_LOCAL_SITE_COMPONENT_SOURCE_SNAPSHOT);
 return {...selection,workspace,root,products,catalogRoot,nativeSite,preparedProof};
}

type DistributionContextV1=Awaited<ReturnType<typeof distributionContextV1>>;

function distributionSourceV1(context:DistributionContextV1,localBundle:boolean,rows?:readonly DistributionRowV1[]){
 const {catalogRoot,variant,workspace,profile,products}=context;
 const catalog=rows??JSON.parse(readFileSync(join(catalogRoot??(()=>{throw Error("Distribution requires a supplied catalog root");})(),"🎠️playgrounds.json"),"utf8")) as readonly DistributionRowV1[];
 const playground=catalog.find(row=>row.variant===variant);
 if(!playground)throw Error("Unknown production playground: "+variant);
 const contribution=loadDevContribution(workspace,playground);
 const site=contribution?.site?JSON.parse(readFileSync(resolveDevContributionFile(workspace,contribution.site,contribution.ownerRoot),"utf8")):undefined;
 const environment:NodeJS.ProcessEnv={...siteShellEnvironmentV1(site,process.env,contribution?.engines),SEMIO_STATIC_SITE:distributionStaticSiteV1(site,process.env.SEMIO_STATIC_SITE,localBundle)};
 const mode=readBuildMode(profile),factories=contribution===undefined?undefined:contribution.browserSessionFactories??[];
 const artifactInputs=distributionArtifactInputsV1(products,mode,environment,factories,contribution?.omitUndeclaredGraph,context.variant);
 return {contribution,environment,mode,artifactInputs};
}

/** 🏗️ Bundles the browser variant over components the build tool already staged through their component targets. */
export class BuildScript extends Script {
  protected readonly localSite: boolean = false;
  protected readonly localBundle: boolean = false;

  async run(args:string[]):Promise<void>{await this.buildDistributionV1(args);}

  protected async buildDistributionV1(args:string[],receipts?:NativeDistributionReceiptsV1,selectedCatalog?:string,frontend?:Readonly<{root:string;environment:Readonly<Record<string,string>>}>):Promise<string|undefined>{
    const context=await distributionContextV1(this.invocation,args,this.localSite||this.localBundle,selectedCatalog);
    const { workspace, root, variant, renderer, profile, catalogRoot, nativeSite, preparedProof }=context;
    const sourceWorkspace=frontend?.root??workspace,sourceRoot=frontend?join(sourceWorkspace,relative(workspace,root)):root;
    if(Boolean(nativeSite)!==Boolean(receipts)||receipts&&!this.localSite)throw Error("Native local-site build requires its issued generation collector");
    const build=async(admission?:ResourceLeaseControl,hold?:AdditionalSiteInputsV1,rows?:readonly DistributionRowV1[]):Promise<string|undefined>=>{
    const {contribution,environment,mode,artifactInputs}=distributionSourceV1(context,this.localBundle,rows);
    const controller = new AbortController();
    let cancelled: NodeJS.Signals | undefined;
    const stop = (signal: NodeJS.Signals): void => { cancelled ??= signal; controller.abort(); };
    const interrupt = (): void => stop("SIGINT"), terminate = (): void => stop("SIGTERM");
    process.once("SIGINT", interrupt); process.once("SIGTERM", terminate);
    try {
      if (contribution?.browserEntry) {
        const { modules, problems } = await linkDistributionEntry({ workspace:sourceWorkspace, entry: resolveDevContributionFile(sourceWorkspace, contribution.browserEntry, contribution.ownerRoot), rendererRoot: sourceRoot, renderer, signal: controller.signal, progress: (count) => { if (count % 500 === 0) console.log(`Linking ${count} modules`); } });
        if (problems.length) throw new Error(`The browser entry does not link (${problems.length}) / Der Browser-Einstieg lässt sich nicht binden:\n${problems.join("\n")}`);
        console.log(`Linked ${modules} modules`);
      }
      let published:PublishedArtifactGenerationV1|undefined;
      const onPublished=distributionPublicationObserverV1(mode,this.localSite,this.localBundle,receipts?.onPublished,generation=>{published=generation;});
      const output=await buildViteArtifact({...(onPublished?{onPublished}:{}),...(receipts?{artifactInputScope:async(group,body)=>await receipts.generations.use(group,body)}:{}),...(hold?{additionalInputs:(control:ResourceLeaseControl,body:(control:ResourceLeaseControl,recheck:()=>Promise<void>)=>Promise<void>)=>hold(control,artifactInputs,body)}:{}),control:admission??scriptCompilerAdmissionControlV1(this.invocation,"vite:entry",0), invocation: this.invocation, mode: mode, artifactInputs, root:sourceRoot, workspace, configLoader: "native", config: contribution ? resolveDevContributionFile(sourceWorkspace, profile === "release" ? contribution.releaseViteConfig ?? contribution.viteConfig : contribution.viteConfig, contribution.ownerRoot) : join(sourceRoot, "🏗️builder/🌐️vite/🟦️.ts"), owner: this.localBundle ? `os-dev:local-bundle:${variant}:react` : this.localSite ? `os-dev:local-site:${variant}:react` : `os-dev:${variant}:react`, signal: this.invocation.control.signal, environment: { ...frameworkOsLockedPrefsEnv({ ...environment, SEMIO_BRAND: undefined }), ...frontend?.environment, SEMIO_SITE_ENGINES: environment.SEMIO_SITE_ENGINES, SEMIO_STATIC_SITE: this.localSite ? "1" : environment.SEMIO_STATIC_SITE, SEMIO_LOCAL_SITE: this.localSite || this.localBundle ? "1" : undefined, ...(this.localSite || this.localBundle ? { SEMIO_PLUGIN_CATALOG: catalogRoot } : {}), SEMIO_PLUGIN: variant, SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: mode, SEMIO_BRAND: undefined, PLAYGROUND_APP_KIND: undefined } });
      if(mode==="release"&&!this.localSite&&!this.localBundle){
        if(!published)throw Error("Published browser generation required");
        const text=browserArtifactRecordV1(published)+"\n",{readNativeCallerAuthorityV1}=await import("../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts");
        if(Buffer.byteLength(text)>readNativeCallerAuthorityV1(this.invocation.capabilities).transport.maximumBytes)throw Error("Original browser artifact receipt transport exceeded");
        await writeOwnedCommandOutputV1(process.stdout,text,scriptCompilerAdmissionControlV1(this.invocation,"vite:browser-artifact-receipt",0));
      }
      return output;
    } catch (error) { if (!cancelled) throw error; process.exitCode = cancelled === "SIGINT" ? 130 : 143; }
    finally { process.removeListener("SIGINT", interrupt); process.removeListener("SIGTERM", terminate); }
    };
    if (this.localSite || this.localBundle) {
      const { withLocalSiteSessionV1 } = await import("../../🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts");
      return withLocalSiteSessionV1(workspace, this.invocation, variant, async (session,projection,control) => {
        if (!this.localSite && !(this.localBundle&&preparedProof)) return build(control,undefined,projection.playgrounds);
        const {selectProductionBrowserComponents}=await import("./🔌️components/🟦️.ts");
        const selected=selectProductionBrowserComponents(session,variant,session.registryPluginId,projection.entries,profile);
        const {withLocalSiteBrowserGroupV1}=await import("../../🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts");
        return build(control,(phase,inputs,body)=>withLocalSiteBrowserGroupV1(workspace,this.invocation,phase,projection.entries,selected.components.map(row=>row.pluginId),(recheck,actual,requests,cores,startup)=>{readRepositoryArtifactGroupRequestsV1([...requests,...inputs]);receipts?.onCores?.(cores,startup);return body(actual,recheck);},receipts?async(group,consume)=>await receipts.support.useSubset(group,consume):undefined,receipts?.pinned,nativeSite?.pagesRelease===true),projection.playgrounds);
      },receipts?.pinned?.control);
    }
    return build();
  }
}

/** 🌐️ Builds a release site from its held isolated session. */
export class LocalSiteBuildScript extends BuildScript {
  protected readonly localSite=true;

  override async run(args: string[]): Promise<void> {
    const {requirePinnedLocalSiteSelectionV1} = await import("../../🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts");
    requirePinnedLocalSiteSelectionV1(this.invocation);
    await super.run(args);
  }

  /** 📋️ Copies the exact Vite inputs from the selected session, then releases the reader before producers start. */
  async readNativeInputsV1(args:string[]):Promise<readonly RepositoryArtifactRequestV1[]>{
    const context=await distributionContextV1(this.invocation,args,true);
    if(!context.nativeSite)throw Error("Exact native local-site selection required");
    const {withLocalSiteSessionV1}=await import("../../🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts");
    return withLocalSiteSessionV1(context.workspace,this.invocation,context.variant,async(_session,projection)=>
      readRepositoryArtifactGroupRequestsV1(distributionSourceV1(context,false,projection.playgrounds).artifactInputs),
    );
  }

  /** 🎫️ Builds the selected native release under its invocation-bound artifact generation collector. */
  async runWithNativeGenerationsV1(args:string[],generations:NativeSiteGenerationsV1,support:NativeSiteGenerationsV1,pinned?:PinnedLocalSiteSourceV1 & Readonly<{frontendLane?:PinnedLocalSiteSourceV1["lane"]}>,onPublished?:(proof:PublishedArtifactProofV1)=>PromiseLike<void>,onCores?:(cores:readonly LocalSiteBrowserCoreV1[],startup:readonly LocalSiteStartupRowV1[])=>void):Promise<string|undefined>{
    const {requirePinnedLocalSiteSelectionV1} = await import("../../🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts");
    const component=requirePinnedLocalSiteSelectionV1(this.invocation,pinned);
    const {requireNativeSiteGenerationsV1}=await import("../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🟦️.ts");
    if(generations===support)throw Error("Distinct native site generation collectors required");
    const released=requireNativeSiteGenerationsV1(generations,this.invocation);
    const {localSiteBrowserSupportRequestsV1}=await import("../../🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts");
    const browserSupport=requireNativeSiteGenerationsV1(support,this.invocation,localSiteBrowserSupportRequestsV1(this.repoRoot));
    const receipts={generations:released,support:browserSupport,...pinned?{pinned}:{},onPublished,onCores};
    if(!pinned)return this.buildDistributionV1(args,receipts);
    const context=await distributionContextV1(this.invocation,args,true);
    const frontendLane=pinned.frontendLane??pinned.lane;
    const [{withFrozenBrowserFrontendV1},{requireFrozenReleaseSourceLaneV1}]=await Promise.all([
      import("../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🌐️frontend/🟦️.ts"),
      import("../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts"),
    ]);
    const frontend=requireFrozenReleaseSourceLaneV1(this.invocation,frontendLane,pinned.control);
    if(frontend.sourceDigest!==(context.nativeSite?.frontendSource??component?.sourceDigest))throw Error("Exact selected browser frontend source required");
    return withFrozenBrowserFrontendV1(this.repoRoot,this.invocation,pinned.control,frontendLane,
      (root,environment)=>this.buildDistributionV1(args,receipts,undefined,{root,environment}));
  }
}

/** 📦️ Builds the regular bundle from the held isolated local session. */
export class LocalBundleBuildScript extends BuildScript {
 protected readonly localBundle = true;
 /** 📦️ Consumes the exact managed session catalog selected by its caller. */
 async runWithCatalogV1(args:string[],catalog:string):Promise<void>{
  const {readOwnedBuildInvocationV1}=await import("../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts");
  if(args.length!==3||args[1]!=="react"||args[2]!=="release")throw Error("Exact local bundle selection required");
  readOwnedBuildInvocationV1(this.repoRoot,this.invocation,["dev","browser-build",args[0]!,"release","--local-bundle"]);
  await this.buildDistributionV1(args,undefined,catalog);
 }
}

/** 🧵️ Receives one carried Original and owns its actual finite distribution compiler scope. */
class CompileScript extends Script {
 async run(args:string[]):Promise<void>{
  if(args.length)throw new Error("compile accepts no free path or configuration arguments");
  const{compileDistributionProductV1}=await import("./🏗️compiler/🟦️.ts"),receipt=await compileDistributionProductV1(this.repoRoot,this.invocation),text=JSON.stringify(receipt),{readNativeCallerAuthorityV1}=await import("../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts");
  if(Buffer.byteLength(text)>readNativeCallerAuthorityV1(this.invocation.capabilities).transport.maximumBytes)throw new Error("Original distribution receipt transport exceeded");await writeOwnedCommandOutputV1(process.stdout,text,scriptCompilerAdmissionControlV1(this.invocation,"vite:distribution-receipt",0));
 }
}

if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, original => (new ScriptRouter(import.meta.dirname).register("compile", CompileScript).register("build", BuildScript).register("build-local-site", LocalSiteBuildScript).register("build-local-bundle", LocalBundleBuildScript).register("inputs", InputsScript).register("complete", CompleteScript)).run(process.argv.slice(2), original));
