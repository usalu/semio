import { usesLeanCargoComponentProfileV1, usesLocalCargoComponentProfileV1 } from "../../🏗️build/🎚️mode/🦀️profile/🟦️.ts";
import {bindHostPlatformJobArgumentsV1} from "../../🏗️build/🎯️host-platform/🟦️.ts";
import { canonicalArchitectureEnvironment, type CanonicalExecutionEnvironment } from "./🌿️environment/🟦️.ts";
export { canonicalArchitectureEnvironment, type CanonicalExecutionEnvironment } from "./🌿️environment/🟦️.ts";
import { buildModePolicy, readBuildMode, type BuildMode } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { admitNativeBuildPipelineV1, admitNativeBuildPlanV1, type NativeBuildGenerationV1, type NativeBuildJobV1, type NativeBuildPipelineV1, type NativeBuildPrimaryGroupV1, type NativeBuildPlanV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass/📋️contract/🟦️.ts";
import { ownerEnvironmentV1 } from "../📦️artifacts/📋️native-orchestration/🌱️environment/🟦️.ts";
import { repoCacheDirectory } from "../🟦️.ts";
import { COMPONENT_PROFILE_POLICIES, SHIPPED_COMPONENT_PROFILE } from "../../../../../💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { readFactoryShardRosterV1 } from "../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🧩️factory-shards/🟦️.ts";
import { runtimeParseTomlV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import { declaredComponentDeploymentDirectoryV1 } from "../../📇️catalog/🚚️deployment/🟦️.ts";
import { refuseCachingV1, refuseCargoManifestV1 } from "../📖️texts/🟦️.ts";


//#region 🧩️ReleaseComponentPlan
/** 🎚️ The one component profile a release compiles (ticket 26/09/23 wave A2): the selected `release`, staged into the
 * schema-owned deliverable directory (the managed selected-mode component product) that describe, receipts, materialization and the trusted catalog read. */

//#endregion

/** 🧱️ One Cargo workspace and the plugin and extension component packages it owns. */
export type ComponentWorkspaceV1 = Readonly<{ manifest: string; packages: readonly string[]; manifests: Readonly<Record<string, string>>; pluginIds: Readonly<Record<string, string>> }>;

/** 🔎️ Every plugin and extension component of the repository, grouped by the workspace that owns it, read from the manifests the Nx plugin's component targets read
 * (`[package.metadata.component]` with a `plugin`/`extension` component kind; the owning workspace is `package.workspace` or the nearest `[workspace]` ancestor).
 * The ordinary inventory includes catalog owners. Exact internal factory members enter through their owner's planned roster.
 * `workspaces` restricts the result to those workspace directories. */
export function componentWorkspacesV1(repoRoot: string, workspaces?: readonly string[]): ComponentWorkspaceV1[] {
  const skipped = new Set<string>([...(JSON.parse(readFileSync(join(repoRoot, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"), "utf8")).generatedDirectories as string[]), ".🧬semio", "temp"]);
  const owners = new Map<string, Map<string, string>>(), pluginIds = new Map<string, string>(), toml = (path: string): any => {
    const text = readFileSync(path, "utf8");
    try { return runtimeParseTomlV1(text); } catch (cause) { throw refuseCargoManifestV1(path, cause); }
  };
  const factoryMembers = new Set<string>();
  const workspaceOf = (manifest: string, declared: unknown): string => {
    if (typeof declared === "string") return resolve(dirname(manifest), declared, "Cargo.toml");
    for (let directory = dirname(manifest); ; directory = dirname(directory)) {
      const candidate = join(directory, "Cargo.toml");
      if (existsSync(candidate) && toml(candidate).workspace) return candidate;
      if (dirname(directory) === directory) return manifest;
    }
  };
  const walk = (directory: string): void => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      if (entry.isDirectory() && !skipped.has(entry.name)) walk(join(directory, entry.name));
      else if (entry.isFile() && entry.name === "Cargo.toml") {
        const manifest = join(directory, entry.name), parsed = toml(manifest), metadata = parsed.package?.metadata;
        if (!metadata?.component?.package || !["plugin", "extension"].includes(metadata.semio?.["component-kind"])) continue;
        const workspace = workspaceOf(manifest, parsed.package.workspace);
        const pluginId = String(metadata.component.package).replace(/^semio:/u, "");
        owners.set(workspace, (owners.get(workspace) ?? new Map()).set(parsed.package.name, manifest));
        pluginIds.set(parsed.package.name, pluginId);
        if (metadata.semio?.["factory-shards"] !== undefined) {
          if (!declaredComponentDeploymentDirectoryV1(readFileSync(manifest, "utf8"))) throw Error("Factory roster requires a deployed catalog owner");
          for (const shard of readFactoryShardRosterV1(parsed) ?? []) {
            factoryMembers.add(JSON.stringify([workspace, pluginId, shard.package, resolve(repoRoot, shard.manifest)]));
          }
        }
      }
    }
  };
  walk(repoRoot);
  for (const [workspace, packages] of owners) for (const [name, manifest] of packages) {
    if (factoryMembers.has(JSON.stringify([workspace, pluginIds.get(name), name, resolve(manifest)]))) packages.delete(name);
  }
  const selected = workspaces?.map((workspace) => resolve(repoRoot, workspace, "Cargo.toml"));
  return [...owners].filter(([manifest]) => !selected || selected.includes(manifest)).sort(([left], [right]) => (selected ? selected.indexOf(left) - selected.indexOf(right) : 0) || owners.get(right)!.size - owners.get(left)!.size || left.localeCompare(right))
    .map(([manifest, packages]) => ({ manifest, packages: [...packages.keys()].sort(), manifests: Object.fromEntries([...packages].sort(([left], [right]) => left.localeCompare(right))), pluginIds: Object.fromEntries([...packages.keys()].sort().map((name) => [name, pluginIds.get(name)!])) }));
}

/** 🗺️ The release driver's plan: one pass per component workspace and release profile, staging each component into its profile's deliverable directory.
 * `pluginIds` restricts the passes to exactly those components (a dev launch builds only its closure); unknown ids are refused.
 * An explicit workspace inventory projects one discovery and validates assignments for the included workspaces; pass inventoryComplete when it is authoritative. Omit it to discover and validate the full live workspace. */
export function componentPassPlanV1(repoRoot: string, pluginIds: ReadonlySet<string> | undefined, mode: BuildMode, workspaces?: readonly ComponentWorkspaceV1[], primaryGroups?: readonly NativeBuildPrimaryGroupV1[], inventoryComplete: boolean = workspaces === undefined): NativeBuildPlanV1 {
  workspaces ??= componentWorkspacesV1(repoRoot);
  const known = new Set(workspaces.flatMap((workspace) => Object.values(workspace.pluginIds)));
  const unknown = [...pluginIds ?? []].filter((id) => !known.has(id));
  if (unknown.length) throw Error(`Release plan names no discovered component: ${unknown.join(", ")}`);
  const assignments=admitNativeBuildPipelineV1({prerequisites:[],jobs:[],...(primaryGroups===undefined?{}:{primaryGroups})}).primaryGroups??[],seen=new Set<string>();
  for(const entry of assignments){
    const workspace=workspaces.find(row=>row.manifest===resolve(repoRoot,entry.workspace));
    if(!workspace&&inventoryComplete)throw refuseCachingV1("failed","cargo.primary-group-requires-a-discovered-workspace",{workspace:String(entry.workspace)});
    for(const name of entry.members){
      const key=JSON.stringify([resolve(repoRoot,entry.workspace),entry.mode,name]);
      if(seen.has(key)||workspace!==undefined&&(!workspace.packages.includes(name)||usesLeanCargoComponentProfileV1(entry.mode,name)!==entry.lean))throw refuseCachingV1("invalid","cargo.invalid-or-duplicate-primary-group-member",{name:String(name)});
      seen.add(key);
    }
  }
  const profile = buildModePolicy(mode).cargoProfile;
  const passes = workspaces.flatMap((workspace, index) => {
    const packages = workspace.packages.filter((name) => !pluginIds || pluginIds.has(workspace.pluginIds[name]!));
    const id = `${profile}-${String(index).padStart(2, "0")}`;
    return [true, false].flatMap(lean => {
      const group = packages.filter(name => usesLeanCargoComponentProfileV1(mode, name) === lean);
      if (!group.length) return [];
      const selected=assignments.filter(row=>row.mode===mode&&row.lean===lean&&resolve(repoRoot,row.workspace)===workspace.manifest);
      const assigned=new Set(selected.flatMap(row=>[...row.members]));
      const parts=selected.map(row=>group.filter(name=>row.members.includes(name))).concat([group.filter(name=>!assigned.has(name))]);
      return parts.flatMap((part,index)=>{
        const base=(lean ? `${id}-lean` : id)+(selected.length?`-g${index}`:"");
        const ordinary=part.filter(name=>!usesLocalCargoComponentProfileV1(mode,name));
        const local=part.filter(name=>usesLocalCargoComponentProfileV1(mode,name));
        const groups=[ordinary,...local.map(name=>[name])];
        return groups.flatMap((names,split)=>names.length?[{
          id:base+(split?`-local-${split}`:""), manifest:workspace.manifest,
          packages:names.map(name=>({name,manifest:workspace.manifests[name]!})),
          target:"wasm32-wasip2",profile,
        }]:[]);
      });
    });
  });
  return admitNativeBuildPlanV1({ version: 1, passes });
}

/** 🚀️ A product's release plan: one Cargo pass per workspace and component profile restricted to `components` (every discovered component when omitted) and the
 * pipeline's jobs with absolute working directories, plus the hook that gives each job its owner policies inside the driver's generation. */
export function nativeBuildPipelinePlanV1(repoRoot: string, pipeline: NativeBuildPipelineV1, mode: BuildMode, components?: ReadonlySet<string>): Readonly<{ plan: NativeBuildPlanV1; jobEnvironment: (job: NativeBuildJobV1, generation?: NativeBuildGenerationV1) => Readonly<Record<string, string>> }> {
  const admitted = admitNativeBuildPipelineV1(pipeline), passes = componentPassPlanV1(repoRoot, components, mode, undefined, admitted.primaryGroups).passes, policies = new Map(admitted.jobs.map((job) => [job.id, job.policies]));
  const policy = buildModePolicy(mode), profile = (value: string): string => {readBuildMode(value);return policy.cargoProfile;};
  const jobs: NativeBuildJobV1[] = admitted.jobs.map((job) => ({ id: job.id, cwd: resolve(repoRoot, job.root), command: bindHostPlatformJobArgumentsV1(job.command,process.platform), after: job.after, profile: profile(job.profile), target: job.target, workerProtocol: job.workerProtocol, ...(job.lane === undefined ? {} : { lane: profile(job.lane) }) }));
  return Object.freeze({ plan: admitNativeBuildPlanV1({ version: 1, passes, jobs, ...(admitted.stageAfter ? { stageAfter: admitted.stageAfter } : {}) }), jobEnvironment: (job: NativeBuildJobV1, generation?: NativeBuildGenerationV1) => ownerEnvironmentV1(job.cwd, policies.get(job.id) ?? [], generation?.build, { ...process.env, SEMIO_BUILD_MODE: readBuildMode(job.profile) }) });
}
