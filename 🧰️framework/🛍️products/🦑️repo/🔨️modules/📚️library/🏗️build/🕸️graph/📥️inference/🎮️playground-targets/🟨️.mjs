import {playgroundReleaseSourceScopeV1} from "./🎯️release-source.mjs";
import{projectSourcePathV1}from"../../../📥️inputs/💾️storage/🟨️.mjs";
import{isOpaqueSourcePathV1,opaqueSourceInputExclusionsV1}from"../../../📥️inputs/👻️opaque-source/🟨️.mjs";
import {playgroundFactoryOwnersV1} from "./🧩️factory-owners.mjs";
import { hostedPlaygroundOwnerV1, playgroundClosureRootsV1 } from "../../../../🕸️dependencies/🧩️runtime/🟨️.mjs";
/** 🎮️ Projects playground catalog rows into session, preparation, activation, serving and site targets. */
import { advanceScriptInvocation, checkScriptInvocation, requireIssuedResourceControlInvocationV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { checkResourceLeaseControl } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { catalogBuildContributionForManifestV1 } from "../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🏗️build/🟦️.ts";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { frameworkOsEngineSourceOwnersV1, frameworkOsDistributionEngineOwnersV1 } from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { resolveDevContributionFile } from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import { distributionGraphEngineSelectionV1 } from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts";
import { memoizedObservedAsyncComputationV1, observedSourceAnalysisV1, observedFs, recordRegistryOwnerV1 } from "../../../../🏗️build/👁️observation/🟨️.mjs";
import { generatedTargetNameV1, generatedTargetOutputsV1 } from "../../../📸️snapshot/🎯️source/🧬️generated/🟨️.mjs";
const { existsSync, lstatSync, readFileSync } = observedFs;
const gname = (id, variant, kind, profile) => generatedTargetNameV1(id, { variant, renderer: kind, transport: kind, profile });

/** 🏷️ Names this component as its roster entry does. */
export const component = "playground-targets";
let POLICY, readToml, buildPath, LIBRARY_ROOT, executionTargetV1, withCacheDecision, PROJECT_BASENAME, readPhysicalSource, loaded, nativePreparation, prepareSourceAnalysesV1, revisionIdentity;

/** 🔌️ Binds this component's dependencies from the revision registry once its needs are wired. */
export function wire(registry) {
  ({ POLICY, buildPath, LIBRARY_ROOT, PROJECT_BASENAME, readPhysicalSource } = registry.coordinates);
  ({ readToml, nativePreparation } = registry.nativeManifests);
  ({ executionTargetV1, withCacheDecision } = registry.targetPolicy);
  ({ loaded } = registry.bootstrap);
  ({ prepareSourceAnalysesV1 } = registry.sourceAnalyses);
  ({ revisionIdentity } = registry);
}

/** 🗺️ Flattens every plugin playground row from Cargo manifests (with authored `distDir`).
 * @param {readonly string[]} configFiles
 * @param {string} workspaceRoot
 * @param {readonly import("../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🏗️build/🟦️.ts").CatalogBuildContributionV1[]} [catalogContributions]
 */
export function collectPlaygroundCatalog(configFiles, workspaceRoot,catalogContributions=[]) {
  if(!catalogContributions.length)return [];
  const candidates = [], playgrounds = [];
  for (const path of configFiles) {
    if (isOpaqueSourcePathV1(path) || !path.endsWith("Cargo.toml") || path.includes("\uFFFD") || path.includes(".🧬semio") || path.startsWith("compose/") || path.startsWith("temp/compose/") || POLICY.generatedDirectories.some((directory) => path.split("/").includes(directory))) continue;
    const buildCatalog=catalogBuildContributionForManifestV1(catalogContributions,path);if(!buildCatalog)continue;
    const manifest = readToml(join(workspaceRoot, path)), metadata = manifest.package?.metadata;
    if (!metadata?.component?.package || !["plugin", "extension"].includes(metadata.semio?.["component-kind"])) continue;
    candidates.push({path,manifest,buildCatalog});
  }
  for (const {path,manifest,buildCatalog} of playgroundFactoryOwnersV1(candidates)) {
    const metadata = manifest.package.metadata, id = metadata.component.package.slice(6), root = buildPath(dirname(path));
    for (const row of metadata.semio.playground ?? []) playgrounds.push({ ...row, ...hostedPlaygroundOwnerV1(row, id), cratePath: root,buildCatalog });
  }
  return playgrounds;
}

/** 🌐️ Per-component `build` / `build-<variant>-site` targets that publish CDN trees: each variant runs the distribution build of its
 * playground row declared on the component crate, and `build` is the union of them. Rows of one development contribution
 * also get `build-site`, which publishes one of those distributions as the plugin's whole static site.
 * @see ../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts */
export function pluginSiteTargetsForCrate(root, allPlaygrounds, stagingProjectRoot, workspaceRoot) {
  const rows = allPlaygrounds.filter((row) => row.cratePath === root);
  if (rows.length === 0) return {};
  if (rows.some(row => !row.distDir) && !stagingProjectRoot) throw Error("Playground site output requires the release producer's staging project");
  const output = row => {
    if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(row.variant)) throw Error("Invalid distribution variant");
    if (row.distDir !== undefined && (typeof row.distDir !== "string" || !row.distDir || /[\\:\u0000-\u001f\u007f]/u.test(row.distDir) || row.distDir.split("/").some(part => !part || part === "." || part === ".."))) throw Error("Invalid distribution output directory");
    return `{workspaceRoot}/.cache/b/p/m/vite/{options.env.SEMIO_BUILD_MODE}/${createHash("sha256").update("os-dev:"+row.variant+":react").digest("hex").slice(0,16)}/out`;
  };
  const targets = {}, distribution = buildPath(relative(workspaceRoot, projectSourcePathV1(join(LIBRARY_ROOT, "../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts"))));
  for (const row of rows) {
    const site = `build-${row.variant}-site`;
    const build = gname("build", row.variant, "react");
    targets[site] = withCacheDecision(executionTargetV1("source", {
      cache: false,
      outputs: [output(row)],
      executor: "repo:noop",
      dependsOn: [`@semio-tech/framework-os-dev:${build}`],
      options: {},
    }), "aggregate", "orders-prerequisites");
  }
  targets.build = withCacheDecision(executionTargetV1("source", { executor: "repo:noop", cache: false, dependsOn: rows.map((row) => `build-${row.variant}-site`), outputs: rows.map(output) }), "aggregate", "orders-prerequisites");
  const covering = rows.find(row => rows.every(other => ["engines", "assets"].every(key => (other[key] ?? []).every(value => (row[key] ?? []).some(held => JSON.stringify(held) === JSON.stringify(value))))));
  if (covering && rows.every(row => row.devContribution && row.devContribution === rows[0].devContribution)) {
    const publication = buildPath(relative(workspaceRoot, projectSourcePathV1(join(LIBRARY_ROOT, "../../../💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts"))));
    const command = mode => `repo ${JSON.stringify(publication)} publish --build ${JSON.stringify(output(covering).replace("{workspaceRoot}/", "").replace("{options.env.SEMIO_BUILD_MODE}", mode))} --contribution ${JSON.stringify(rows[0].devContribution)} --variants ${rows.map(row => row.variant).join(",")}`;
    targets["build-site"] = withCacheDecision(executionTargetV1("source", {
      cache: false,
      metadata: { semio: { sourceInputObservation: "freshness" } },
      outputs: [],
      dependsOn: [`@semio-tech/framework-os-dev:${gname("build", covering.variant, "react")}`],
      options: { cwd: "{workspaceRoot}", command: command("release"), forwardAllArgs: true },
      configurations: { prototype: { command: command("prototype") }, release: { command: command("release") } },
    }), "side-effecting", "mutates-workspace");
  }
  return targets;
}

/** 🧊️ Admits one owner registry object once; its canonical declaration is immutable for the lifetime of that object. */
const admittedRegistries=new WeakMap();
function admittedRegistry(registry){
 if(registry===null||typeof registry!=="object")return createRequire(import.meta.url)("../../🚪️admission/🟦️.ts").readBuildOwnerRegistryV1(registry);
 let declaration=admittedRegistries.get(registry);
 if(!declaration){declaration=createRequire(import.meta.url)("../../🚪️admission/🟦️.ts").readBuildOwnerRegistryV1(registry);admittedRegistries.set(registry,declaration);}
 return declaration;
}

/** 🏞️ Constructs admitted site targets only through their physical canonical release producer. */
export function playgroundSiteTargetsForAdmissionV1(root,playgrounds,workspaceRoot,registry,selectedTargets){
 const rows=playgrounds.filter(row=>row.cratePath===root),names=new Set(["build","build-site",...rows.map(row=>"build-"+row.variant+"-site")]);
 if(!rows.length||selectedTargets!==undefined&&!selectedTargets.some(name=>names.has(name)))return {};
 const declaration=admittedRegistry(registry),owner=declaration.owners.find(owner=>owner.name==="@semio-tech/framework-os-dev");recordRegistryOwnerV1(workspaceRoot,"@semio-tech/framework-os-dev",owner);
 if(!owner||owner.manifest!==(owner.root==="."?PROJECT_BASENAME:owner.root+"/"+PROJECT_BASENAME))throw Error("Playground site output requires the release producer's staging project");
 const project=JSON.parse(readPhysicalSource(join(workspaceRoot,owner.manifest)).toString("utf8"));
 if(project.name!==owner.name||project.root!==undefined&&project.root!==owner.root)throw Error("Canonical playground release staging producer differs");
 return pluginSiteTargetsForCrate(root,rows,owner.root,workspaceRoot);
}

/** 🏗️ Gives each Cargo-declared playground session an independent generated artifact: a pure function of the committed
 * semantic descriptors of its runtime closure, so no session waits on a component build.
 * @returns {import("../🟨️.d.mts").GeneratedProjectV1["targets"]} */
export function playgroundSessionTargets(configFiles, workspaceRoot,catalogContributions=[]) {
  if(!catalogContributions.length)return {};
  const components = new Map(), playgrounds = new Map();
  for (const file of configFiles) {
    if (isOpaqueSourcePathV1(file) || !file.endsWith("Cargo.toml") || file.includes("\uFFFD") || file.includes(".🧬semio") || file.startsWith("compose/") || file.startsWith("temp/compose/") || POLICY.generatedDirectories.some(directory => file.split("/").includes(directory))) continue;
    const buildCatalog=catalogBuildContributionForManifestV1(catalogContributions,file);if(!buildCatalog)continue;
    const manifest=readToml(join(workspaceRoot,file)), metadata=manifest.package?.metadata;
    if(!metadata?.component?.package || !["plugin","extension"].includes(metadata.semio?.["component-kind"])) continue;
    const pluginId=metadata.component.package.slice(6), root=buildPath(dirname(file)), projectFile=join(workspaceRoot,root,PROJECT_BASENAME);
    components.set(pluginId,{...metadata.semio,pluginId,ownerRoot:buildPath(join(root,"..","..")),project:existsSync(projectFile)?JSON.parse(readFileSync(projectFile,"utf8")).name:manifest.package.name,dependsOn:[...(metadata.semio.extends?[metadata.semio.extends]:[]),...(metadata.semio["depends-on"]??[])]});
    for(const row of metadata.semio.playground??[]) {
      if(typeof row.variant!=="string" || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(row.variant) || playgrounds.has(row.variant)) throw new Error("Invalid or duplicate playground variant in "+file);
      playgrounds.set(row.variant,{...row,...hostedPlaygroundOwnerV1(row,pluginId),buildCatalog});
    }
  }
  return Object.fromEntries([...playgrounds].sort(([a],[b])=>a.localeCompare(b)).map(([variant,row])=>["session-"+variant,withCacheDecision(executionTargetV1("source",{
    cache:true,
    inputs:["default",{dependentTasksOutputFiles:"**/*",transitive:true},...[...loaded.runtimeComponentClosure([...components.values()],playgroundClosureRootsV1(row))].sort().flatMap(id=>["🛂️.descriptor.semio","🔣️.json"].map(name=>`{workspaceRoot}/${components.get(id).ownerRoot}/${name}`))],
    dependsOn:[row.buildCatalog.project+":"+row.buildCatalog.generateTarget],
    outputs:["{workspaceRoot}/.cache/b/p/m/browser/{options.env.SEMIO_BUILD_MODE}/sessions/"+variant],
    options:{command:"repo ./📜️script.ts session "+variant,env:{SEMIO_PLUGIN_CATALOG:join(workspaceRoot,row.buildCatalog.publication.outputRoot)}},
  }),"deterministic","pure-function-of-inputs")]));
}

/** 🧮️ The playground component scan of one catalog: the Cargo manifests that declare components and playgrounds, with the project files they resolved. */
const playgroundScans=new Map(),PLAYGROUND_SCANS_KEPT=4,playgroundScanCounts={computed:0,reused:0};

/** 📊️ How often the component scan ran and how often a recorded one answered, for the tests that pin the sharing.
 * @returns {{computed:number,reused:number,kept:number}} */
export function playgroundComponentScanCountsV1(){return{...playgroundScanCounts,kept:playgroundScans.size};}

/** 🔑️ Names a catalog by its workspace, its manifests and its build contributions, so another catalog never shares a scan. */
export function playgroundCatalogDigestV1(configFiles,workspaceRoot,catalogContributions){return createHash("sha256").update(JSON.stringify([workspaceRoot,configFiles,catalogContributions])).digest("hex");}

/** 🔭️ Scans the catalog once per digest: a later call replays the observations the scan was made from into the observation it runs in, and scans again only when one of them moved. Every call gets its own maps. */
export async function playgroundComponentScanV1(configFiles, workspaceRoot, catalogContributions, heartbeat) {
  const key=playgroundCatalogDigestV1(configFiles,workspaceRoot,catalogContributions);
  if(!playgroundScans.has(key)&&playgroundScans.size>=PLAYGROUND_SCANS_KEPT)playgroundScans.delete(playgroundScans.keys().next().value);
  let ran=false;
  const scan=await memoizedObservedAsyncComputationV1(playgroundScans,key,async()=>{ran=true;return scanPlaygroundComponentsV1(configFiles,workspaceRoot,catalogContributions,heartbeat);},async()=>{});
  playgroundScanCounts[ran?"computed":"reused"]++;
  if(!ran)await heartbeat();
  return{components:new Map(scan.components),playgrounds:[...scan.playgrounds],projectOwners:new Map(scan.projectOwners)};
}

async function scanPlaygroundComponentsV1(configFiles, workspaceRoot, catalogContributions, heartbeat) {
  await heartbeat();
  const components = new Map(), playgrounds = [], projectOwners = new Map(), candidates = [];
  const projectAt = (root) => {
    const path = join(workspaceRoot, root, PROJECT_BASENAME);
    if (!projectOwners.has(root)) projectOwners.set(root, existsSync(path) ? JSON.parse(readFileSync(path, "utf8")) : undefined);
    return projectOwners.get(root);
  };
  let manifestIndex=0;for (const path of configFiles) {
    if(++manifestIndex%16===0)await heartbeat();
    if (isOpaqueSourcePathV1(path) || !path.endsWith("Cargo.toml") || path.includes("\uFFFD") || path.includes(".🧬semio") || path.startsWith("compose/") || path.startsWith("temp/compose/") || POLICY.generatedDirectories.some((directory) => path.split("/").includes(directory))) continue;
    const buildCatalog=catalogBuildContributionForManifestV1(catalogContributions,path);if(!buildCatalog)continue;
    const manifest = readToml(join(workspaceRoot, path)), metadata = manifest.package?.metadata;
    if (!metadata?.component?.package || !["plugin", "extension"].includes(metadata.semio?.["component-kind"])) continue;
    candidates.push({path,manifest,buildCatalog});
  }
  for (const {path,manifest,buildCatalog} of playgroundFactoryOwnersV1(candidates)) {
    const metadata = manifest.package.metadata, id = metadata.component.package.slice(6), root = buildPath(dirname(path));
    components.set(id, { ...metadata.semio, cratePath: root, project: projectAt(root)?.name ?? manifest.package.name });
    for (const row of metadata.semio.playground ?? []) playgrounds.push({ ...row, ...hostedPlaygroundOwnerV1(row, id), cratePath: root,buildCatalog });
  }
  return { components, playgrounds, projectOwners };
}

/** 🧵️ Declares completed runtime prerequisites, cacheable validation and profile-specific browser producers.
 * A lane's preparation is a cached verdict over the `component` targets of its closure (each replays from its own receipt), so no lane compiles; its
 * activation owns a restorable runtime directory and hashes the owner trees of the components it records. The production Vite bundle replays from the
 * receipt of its store output over the `viteBundleSources` contract (the framework and os-dev trees, the lane's owner roots and development contribution). */
/** 🎯️ Generated Nx targets for every playground preparation, activation, install and serve command.
 * @param {readonly string[]} configFiles
 * @param {string} workspaceRoot
 * @param {string} projectRoot
 * @returns {Record<string, { cache: boolean, continuous?: boolean, dependsOn: string[], outputs: string[], inputs?: unknown[], metadata?: { semio?: { orchestrator?: boolean, execution?: object, runtimeInputAdmission?: object } }, options: { command: string, forwardAllArgs?: boolean } }>}
 * 🏠️ Boot closure: host sessions must serve before the full catalog materializes. `appScoped: true` keeps the host's own depends-on/consumes without the host-fanout that otherwise selects every crate.
 * ⚡ `serve` must not wait on activate: warm `served` boots from already-staged modules (content-hash freshness inside ServeScript) in seconds. `dev` still depends on boot-only activate so the host is materialized before Vite, then the activation Vite plugin prefetches the rest on demand.
 * 🌐️ `S_HUB_URL` and `S_DATA_DIR` are baked into the bundle at Vite `define` time (`🏗️builder/🌐️vite/🟦️.ts:237`, `import.meta.env.VITE_S_HUB_URL`), so two bundles that differ only by which hub they sign in against are DIFFERENT artifacts. Without these env inputs the cache key ignores them and a cached bundle silently answers for the wrong hub.
 */
export async function playgroundPreparationTargets(configFiles, workspaceRoot, projectRoot, contracts = {},catalogContributions=[],context,selectedTargets) {
  if(!catalogContributions.length)return {};
  if(!context?.invocation&&!context?.preparationControl)throw Error("Original playground preparation invocation required");
  const advance=async phase=>{
    if(context.preparationControl)return context.preparationControl.advance(phase);
    const lease=context.phaseControl;
    if(lease){requireIssuedResourceControlInvocationV1(lease,context.invocation);checkScriptInvocation(context.invocation);checkResourceLeaseControl(lease);}
    await advanceScriptInvocation(context.invocation,phase,"running");
    if(lease)checkResourceLeaseControl(lease);
  };
  await advance("build:playground-components");
  const nativeFiles = new Map(), nativeClosures = new Map(), nativeHostOwners = new Map(), nativePlans = new Map();
  const scan = await playgroundComponentScanV1(configFiles, workspaceRoot, catalogContributions, () => advance("build:playground-components"));
  const { components, playgrounds, projectOwners } = scan;
  const componentPrerequisites=async id=>{if(!nativePlans.has(id)){await advance("build:playground-native");nativePlans.set(id,nativePreparation(components.get(id).cratePath,workspaceRoot,contracts,false,nativeFiles,nativeClosures).map(contract=>contract.target));}return nativePlans.get(id);};
  const componentTargetsOf=async ids=>{const targets=[];for(const id of [...ids].sort()){await componentPrerequisites(id);targets.push(`${components.get(id).project}:component`);}return targets;};
  const ownerSources=ids=>[...new Set([...ids].map(id=>{const parts=components.get(id).cratePath.split("/");return parts.length>=4&&parts.slice(-3).join("/")==="🧩️component/📦️packages/🦀️rust"?parts.slice(0,-3).join("/"):parts.join("/");}))].sort().flatMap(owner=>[`{workspaceRoot}/${owner}/**/*`,...opaqueSourceInputExclusionsV1(`{workspaceRoot}/${owner}`),...POLICY.generatedDirectories.map(directory=>`!{workspaceRoot}/${owner}/**/${directory}/**/*`)]);
  const transitiveOutputs={ dependentTasksOutputFiles: "**/*", transitive: true };
  const orchestrator = { semio: { orchestrator: true } };
  const projectAt = (root) => {
    const path = join(workspaceRoot, root, PROJECT_BASENAME);
    if (!projectOwners.has(root)) projectOwners.set(root, existsSync(path) ? JSON.parse(readFileSync(path, "utf8")) : undefined);
    return projectOwners.get(root);
  };

  const allVariants=selectedTargets===undefined||selectedTargets.includes("build-all-playground-cdn-sites");
  const requestedVariants=allVariants?undefined:new Set(selectedTargets.flatMap(playgroundPreparationVariantsV1));
  const variants=requestedVariants===undefined?playgrounds:playgrounds.filter(row=>requestedVariants.has(row.variant));
  if(!allVariants&&variants.length===0)return {};

  const wgpuSourceRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu";
  const wgpuRoot = `${wgpuSourceRoot}/📦️packages/🟦️typescript`, wgpuProject = projectAt(wgpuRoot);
  const devRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
  const freshness = { semio: { sourceInputObservation: "freshness" } };
  const liveInputs = (inputs, entries) => ({
    inputs: inputs.map(path => `{workspaceRoot}/${path}`),
    metadata: { semio: { ...freshness.semio, runtimeSourceEntries: entries.map(path => `{workspaceRoot}/${path}`) } },
  });
  if (!wgpuProject?.name || !["prototype","release"].every(mode=>wgpuProject.targets?.wasm?.configurations?.[mode]?.env?.SEMIO_BUILD_MODE===mode)) throw new Error(`WGPU renderer must name both authored wasm profile producers: ${wgpuRoot}`);
  const flowRoot="🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/📦️packages/🦀️rust", flowProject=projectAt(flowRoot);
  if(!flowProject?.name || !flowProject.targets?.wasm)throw new Error(`Flow must name its authored browser producer: ${flowRoot}`);
  const enginePrerequisites = owners => owners.map(root=>{const project=projectAt(root);if(!project?.name||!project.targets?.wasm)throw Error(`Engine must name its authored producer: ${root}`);return `${project.name}:wasm`;});
  const rendererEngines=enginePrerequisites(frameworkOsEngineSourceOwnersV1("renderer"));
  const nativeHostView={kind:(path)=>{try{const stat=lstatSync(join(workspaceRoot,path));return stat.isSymbolicLink()?"symlink":stat.isDirectory()?"directory":stat.isFile()?"file":null;}catch(error){if(error.code==="ENOENT")return null;throw error;}},readText:(path)=>readFileSync(join(workspaceRoot,path),"utf8"),admitScript:(path)=>observedSourceAnalysisV1(prepareSourceAnalysesV1().nativeScript,join(workspaceRoot,path))};
  const nativeHostOwner = root => { if (!nativeHostOwners.has(root)) nativeHostOwners.set(root, loaded.nativeHostSourceFactsV1(root, nativeHostView)); return nativeHostOwners.get(root); };
  const result = {};
  for (const playground of variants) {
    await advance("build:playground-variants");
    if (typeof playground.variant !== "string" || playground.variant.length > 256 || !/^[a-z0-9]+(?:-[a-z0-9]+)*$(?![\s\S])/u.test(playground.variant)) throw Error("Invalid playground variant");
    const composition = playground.compositionConfigPath === undefined ? undefined : loaded.playgroundCompositionPathV1(playground.compositionConfigPath), wgpuPort = playground.ports?.wgpu;
    if (!Number.isSafeInteger(wgpuPort) || wgpuPort < 1 || wgpuPort > 65535) throw Error("Invalid declared WGPU listener port");
    const componentRows = [...components].map(([pluginId,row])=>({...row,pluginId,dependsOn:[...(row.extends?[row.extends]:[]),...(row["depends-on"]??[])]}));
    const sources=[...(playground.engines??[]).map(path=>buildPath(relative(workspaceRoot,resolve(workspaceRoot,path,PROJECT_BASENAME)))),...[playground.nativeHost,playground.mcpHost].filter(Boolean).flatMap(host=>[`${host.cratePath}/Cargo.toml`,`${host.cratePath}/${PROJECT_BASENAME}`]),...(playground.devContribution?[playground.devContribution]:[]),...(composition===undefined?[]:[composition])];
    const request={component:playground.pluginId,appScoped:playground.app!==undefined||playground.guests!==undefined,...(playground.guests===undefined?{}:{guests:playground.guests}),sources};
    let admission=loaded.runtimeInputAdmissionV1(componentRows,playgroundClosureRootsV1(playground),sources,path=>existsSync(join(workspaceRoot,path)));
    if(admission.status==="admitted")for(const id of admission.selected){try{await componentPrerequisites(id);}catch(error){if(error.code!=="NATIVE_INPUT_ADMISSION")throw error;const missing=buildPath(relative(workspaceRoot,error.manifest));sources.push(missing);admission={schemaVersion:1,status:"refused",missing:{kind:"source",value:missing}};break;}}
    if(admission.status==="refused") {
      const command=`repo ${JSON.stringify(join(workspaceRoot,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/📜️script.ts"))} runtime-input-check ${Buffer.from(JSON.stringify(request)).toString("base64")}`;
      const target=withCacheDecision(executionTargetV1("source",{cache:false,outputs:[],dependsOn:[],inputs:["{workspaceRoot}/**/Cargo.toml","{workspaceRoot}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs","{workspaceRoot}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/**/*"],metadata:{semio:{runtimeInputAdmission:admission}},options:{command,forwardAllArgs:false}}),"diagnostic","admission-refusal");
      const names=[`runtime-input-admission-${playground.variant}`,gname("build-release",playground.variant,"react"),`local-site-session-${playground.variant}`,`build-local-site-${playground.variant}-react-release`,`build-local-bundle-${playground.variant}-react-release`];
      for(const profile of ["prototype","release"]){for(const engine of ["react","wgpu"])for(const operation of ["prepare","activate","serve","dev"])names.push(gname(operation,playground.variant,engine,profile));names.push(gname("prepare-native",playground.variant,"native",profile),`run-${playground.variant}-native-${profile}`,`smoke-${playground.variant}-native-${profile}`);if(playground.mcpHost)for(const transport of ["stdio","http"])names.push(gname("mcp",playground.variant,transport,profile));}
      for(const name of names)result[name]=target;
      continue;
    }
    const nativeHost=loaded.admitPlaygroundNativeHostV1(playground.nativeHost,nativeHostOwner,`playground ${playground.variant}, nativeHost`);
    const mcpHost=loaded.admitPlaygroundNativeHostV1(playground.mcpHost,nativeHostOwner,`playground ${playground.variant}, mcpHost`);
    if(mcpHost)for(const profile of ["prototype","release"])for(const transport of ["stdio","http"])result[gname("mcp",playground.variant,transport,profile)]=withCacheDecision({cache:false,continuous:true,outputs:[],dependsOn:[`${mcpHost.project}:${mcpHost.target}`],options:{command:`repo ../../../📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📜️script.ts mcp ${playground.variant} ${profile} ${transport}`,forwardAllArgs:true}},"continuous","serves-until-stopped");
    const bootSelected = loaded.runtimeComponentClosure(componentRows, playgroundClosureRootsV1(playground, "boot"));
    const selected = loaded.runtimeComponentClosure(componentRows, playgroundClosureRootsV1(playground));
    const bootComponents=await componentTargetsOf(bootSelected),selectedComponents=await componentTargetsOf(selected);
    const engines = new Set([...new Set([...(playground.engines ?? []), ...loaded.declaredBrowserSessionEnginesV1(workspaceRoot, playground.devContribution)])].map((path) => {
      const root = buildPath(relative(workspaceRoot, resolve(workspaceRoot, path))), project = projectAt(root);
      if (root.startsWith("../") || !project?.name || !project.targets?.wasm) throw new Error(`Playground engine must name an authored wasm producer: ${path}`);
      return `${project.name}:wasm`;
    }));
    const contribution = playground.devContribution === undefined ? undefined : JSON.parse(readFileSync(join(workspaceRoot, playground.devContribution), "utf8"));
    const sitePath=contribution?.site===undefined?undefined:resolveDevContributionFile(workspaceRoot,contribution.site,contribution.ownerRoot);
    const site=sitePath===undefined?undefined:JSON.parse(readFileSync(sitePath,"utf8"));
    const engineSelection=distributionGraphEngineSelectionV1(site,contribution?.engines),selectedEngines=engineSelection.selected;
    const distributionEngines = enginePrerequisites(frameworkOsDistributionEngineOwnersV1(
      contribution === undefined ? undefined : contribution.browserSessionFactories ?? [],
      selectedEngines,
      contribution?.omitUndeclaredGraph,
    ));
    const reactInputs = contribution === undefined
      ? liveInputs([], [`${devRoot}/🏗️builder/🌐️vite/🟦️.ts`, `${devRoot}/🚀️entry/🟦️.ts`])
      : liveInputs([playground.devContribution,...sitePath===undefined?[]:[buildPath(relative(workspaceRoot,sitePath))]], [contribution.viteConfig, contribution.browserEntry]);
    const wgpuInputs = liveInputs([], [composition ?? `${wgpuSourceRoot}/🌐️server/🎚️config/🟦️.ts`]);
    const nativeLaunchSources = [
      ...(playground.nativeLaunchPolicy === undefined ? [] : [playground.nativeLaunchPolicy]),
      ...(components.get(playground.pluginId).assets ?? [])
        .filter(asset => asset.kind === "mesh-collection" && (asset.app === undefined || asset.app === playground.app))
        .map(asset => asset.catalog),
    ];
    const nativeInputs = [transitiveOutputs, ...[...new Set(nativeLaunchSources)].map(path => `{workspaceRoot}/${loaded.playgroundCompositionPathV1(path)}`)];
    for (const profile of ["prototype", "release"]) {
      const nativeScript = "repo ../../../📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📜️script.ts";
      result[gname("prepare-native",playground.variant,"native",profile)] = withCacheDecision({
        cache: true,
        outputs: generatedTargetOutputsV1("prepare-native",{variant:playground.variant,profile}),
        inputs: [transitiveOutputs],
        dependsOn: [`@semio-tech/plugin-registry:session-${playground.variant}`, ...selectedComponents],
        options: { command: `repo ../../../📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/📜️script.ts publish ${playground.variant} ${profile}`, forwardAllArgs: false },
      }, "deterministic", "pure-function-of-inputs");
      for (const operation of ["run", "smoke"]) result[gname(operation+"-native",playground.variant,"native",profile)] = withCacheDecision({
        cache: false, continuous: false, outputs: [],
        inputs: nativeInputs, metadata: freshness,
        dependsOn: [gname("prepare-native",playground.variant,"native",profile), `${nativeHost?.project??wgpuProject.name}:${nativeHost?.target??"native-build"}`],
        options: { command: `${nativeScript} run ${playground.variant} ${profile}${operation === "smoke" ? " --smoke" : ""}`, forwardAllArgs: true },
      }, "live", "drives-running-process");
      result[gname("serve",playground.variant,"react",profile)] = withCacheDecision({ ...reactInputs, cache: false, continuous: true, outputs: [], dependsOn: [`@semio-tech/plugin-registry:session-${playground.variant}`], options: { command: `repo ./📜️script.ts serve ${playground.variant} react ${profile}` } }, "continuous", "serves-until-stopped");
      result[gname("dev",playground.variant,"react",profile)] = withCacheDecision({ ...reactInputs, cache: false, continuous: true, outputs: [], dependsOn: [gname("activate",playground.variant,"react",profile)], options: { command: `repo ./📜️script.ts serve ${playground.variant} react ${profile}` } }, "continuous", "serves-until-stopped");
      result[gname("activate",playground.variant,"react",profile)] = withCacheDecision({
      cache: true,
      parallelism: false,
      metadata: freshness,
      outputs: generatedTargetOutputsV1("activate",{variant:playground.variant,renderer:"react",profile}),
      inputs: [transitiveOutputs, ...ownerSources(bootSelected)],
      dependsOn: [gname("prepare",playground.variant,"react",profile)],
      options: { command: `repo ./📜️script.ts activate ${playground.variant} react ${profile}` },
      }, "deterministic", "pure-function-of-inputs");
      result[gname("prepare",playground.variant,"react",profile)] = withCacheDecision({
      cache: true,
      outputs: [],
      inputs: [transitiveOutputs],
      dependsOn: [`@semio-tech/plugin-registry:session-${playground.variant}`, "@semio-tech/framework-plugin-web:support", "semio-os-infinite:fonts", ...rendererEngines, ...engines, ...bootComponents],
      options: { command: `repo ./📜️script.ts prepare ${playground.variant} react ${profile}` },
      }, "deterministic", "check-without-outputs");
      for (const command of ["serve", "dev"]) result[gname(command,playground.variant,"wgpu",profile)] = withCacheDecision({ ...wgpuInputs, cache: false, continuous: true, outputs: [], dependsOn: [gname("activate",playground.variant,"wgpu",profile)], options: { command: `repo ../../../📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/📜️script.ts serve ${playground.variant} ${profile} --port ${wgpuPort}`, ...(composition===undefined?{}:{env:{SEMIO_WGPU_COMPOSITION_PATH:composition}}) } }, "continuous", "serves-until-stopped");
      result[gname("activate",playground.variant,"wgpu",profile)] = withCacheDecision({
      cache: true,
      parallelism: false,
      metadata: freshness,
      outputs: generatedTargetOutputsV1("activate",{variant:playground.variant,renderer:"wgpu",profile}),
      inputs: [transitiveOutputs, ...ownerSources(bootSelected)],
      dependsOn: [gname("prepare",playground.variant,"wgpu",profile)],
      options: { command: `repo ./📜️script.ts activate ${playground.variant} wgpu ${profile}` },
      }, "deterministic", "pure-function-of-inputs");
      result[gname("prepare",playground.variant,"wgpu",profile)] = withCacheDecision({
      cache: true,
      outputs: [],
      inputs: [transitiveOutputs],
      dependsOn: [`@semio-tech/plugin-registry:session-${playground.variant}`, "@semio-tech/framework-plugin-web:support", "semio-os-infinite:fonts", `${wgpuProject.name}:wasm`, `${wgpuProject.name}:generate-browser-boot`, `${wgpuProject.name}:generate-frame-worker`, `${wgpuProject.name}:generate-renderer-boot`, ...bootComponents],
      options: { command: `repo ./📜️script.ts prepare ${playground.variant} wgpu ${profile}` },
      }, "deterministic", "check-without-outputs");
    }
    const name = gname("build-release",playground.variant,"react");
    const contributionSources = contribution === undefined ? [] : [`{workspaceRoot}/${playground.devContribution}`, ...(typeof contribution.ownerRoot === "string" ? [`{workspaceRoot}/${buildPath(contribution.ownerRoot)}/**/*`] : []), ...(contribution.browserSessionFactories ?? []).filter(row => typeof row.engine === "string").map(row => `{workspaceRoot}/${buildPath(row.engine).replace(/^\.\//u, "")}/**/*`)];
    const releaseSource = playgroundReleaseSourceScopeV1(contribution, buildPath(relative(workspaceRoot, resolve(workspaceRoot, projectRoot, "../.."))));
    if (Object.hasOwn(result, name)) throw Error(`Ambiguous playground release target ${name}`);
    result[name] = withCacheDecision({
      cache: true,
      parallelism: false,
      metadata: releaseSource.metadata,
      outputs: generatedTargetOutputsV1("build-release",{variant:playground.variant}),
      inputs: ["production", "^production", ...releaseSource.inputs, transitiveOutputs, ...ownerSources(selected), ...contributionSources, { env: "S_HUB_URL" }, { env: "S_DATA_DIR" }, { runtime: `repo ${JSON.stringify(buildPath(relative(workspaceRoot, resolve(workspaceRoot, projectRoot, "../../🚚️distribution/📜️script.ts"))))} inputs` }],
      dependsOn: [`@semio-tech/plugin-registry:session-${playground.variant}`, "@semio-tech/framework-plugin-web:support", "semio-os-infinite:fonts", "semio-framework-canvas:stage-runtime-assets", ...(engineSelection.includeFlow ? [`${flowProject.name}:wasm`] : []), ...distributionEngines, ...engines, ...selectedComponents, "@semio-tech/assets:build"],
      options: { command: `repo ../../🚚️distribution/📜️script.ts build ${playground.variant} react release`, forwardAllArgs: true, env:engineSelection.environment },
    }, "deterministic", "pure-function-of-inputs");
    if (contribution?.site) {
      const variant=playground.variant, sessionName=gname("local-site-session",variant), catalogRoot=join(workspaceRoot,".cache/b/p/m/browser/release/static-sites",variant,"session");
      result[sessionName]=withCacheDecision(executionTargetV1("source",{cache:false,outputs:generatedTargetOutputsV1("local-site-session",{variant}),inputs:[transitiveOutputs,...ownerSources(selected)],dependsOn:selectedComponents,options:{command:`repo ${JSON.stringify(join(workspaceRoot,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📜️script.ts"))} local-site-session ${variant}`,forwardAllArgs:false}}),"side-effecting","mutates-workspace");
      const localBuild = gname("build-local-site-release", variant);
      if (Object.hasOwn(result, localBuild)) throw Error(`Ambiguous playground release target ${localBuild}`);
      result[localBuild]={...result[name],inputs:[...result[name].inputs,{env:"SEMIO_LOCAL_SITE_SOURCE_SNAPSHOT"}],outputs:generatedTargetOutputsV1("build-local-site-release",{variant}),dependsOn:result[name].dependsOn.map(dep=>dep===`@semio-tech/plugin-registry:session-${variant}`?sessionName:dep),options:{command:`repo ../../🚚️distribution/📜️script.ts build-local-site ${variant} react release`,forwardAllArgs:false,env:{...result[name].options.env,SEMIO_PLUGIN_CATALOG:catalogRoot}}};
      const localBundle = gname("build-local-bundle-release", variant);
      if (Object.hasOwn(result, localBundle)) throw Error(`Ambiguous playground release target ${localBundle}`);
      result[localBundle]={...result[localBuild],inputs:result[name].inputs,outputs:generatedTargetOutputsV1("build-local-bundle-release",{variant}),options:{...result[localBuild].options,command:`repo ../../🚚️distribution/📜️script.ts build-local-bundle ${variant} react release`}};
    }
    result[gname("build",playground.variant,"react")] = {
      ...result[name], outputs: generatedTargetOutputsV1("build",{variant:playground.variant}),
      configurations: {
        prototype: { command: `repo ../../🚚️distribution/📜️script.ts build ${playground.variant} react prototype` },
        release: { command: `repo ../../🚚️distribution/📜️script.ts build ${playground.variant} react release` },
      },
    };
  }
  for (const playground of variants) for (const renderer of ["react", "wgpu"]) {
    const prototype = result[gname("prepare",playground.variant,renderer,"prototype")];
    const release = result[gname("prepare",playground.variant,renderer,"release")];
    if (!prototype || !release) continue;
    result[`prepare-${playground.variant}-${renderer}`] = {
      ...prototype,
      dependsOn: prototype.dependsOn.map(target => target.replace(/:wasm-release$/, ":wasm")),
      configurations: {
        prototype: { command: prototype.options.command },
        release: { command: release.options.command },
      },
    };
  }
  const pluginSiteReleases = playgrounds.filter((row) => row.distDir !== undefined).map((row) => gname("build", row.variant, "react"));
  if (allVariants&&pluginSiteReleases.length>0) {
    result["build-all-playground-cdn-sites"] = withCacheDecision({
      cache: false,
      metadata: orchestrator,
      dependsOn: pluginSiteReleases,
      outputs: [],
      options: { command: "repo ../../🚚️distribution/📜️script.ts complete", forwardAllArgs: false },
    }, "side-effecting", "publishes-remote");
  }
  return Object.fromEntries(Object.entries(result).map(([name,target])=>{
    const owner=playgrounds.filter(row=>name.includes("-"+row.variant+"-")||name.endsWith("-"+row.variant)).sort((a,b)=>b.variant.length-a.variant.length)[0]?.buildCatalog;
    if(owner)target={...target,options:{...target.options,env:{...target.options?.env,SEMIO_PLUGIN_CATALOG:target.options?.env?.SEMIO_PLUGIN_CATALOG??join(workspaceRoot,owner.publication.outputRoot)}}};
    return [name,target.metadata?.semio?.execution ? target : executionTargetV1("orchestration",target)];
  }));
}

/** 🎛️ Identifies variants that can declare a preparation, browser, native or MCP target. */
function playgroundPreparationVariantsV1(target) {
  const localSite = /^build-local-(?:site|bundle)-(.+)-react-release$/.exec(target)?.[1];
  if (localSite !== undefined) return [localSite, "local-site-" + localSite];
  const variant = /^local-site-session-(.+)$/.exec(target)?.[1]
    ?? /^runtime-input-admission-(.+)$/.exec(target)?.[1]
    ?? /^(?:prepare|activate|serve|dev|run|smoke|build)-(.+)-(?:react|wgpu|native)(?:-(?:prototype|release))?$/.exec(target)?.[1]
    ?? /^mcp-(.+)-(?:prototype|release)-(?:stdio|http)$/.exec(target)?.[1];
  return variant === undefined ? [] : [variant];
}
