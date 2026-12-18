import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

/** 📦️ One planned component package and its manifest. */
export type NativeBuildPackageV1 = Readonly<{ name: string; manifest: string }>;

/** 🛣️ One Cargo pass declares packages, profile and target; actual generation custody owns its staging. */
export type NativeBuildPassV1 = Readonly<{ id: string; manifest: string; packages: readonly NativeBuildPackageV1[]; target: string; profile: string }>;

/** 🏃️ A command the driver runs under its jobserver once every completion it names happened (`JobV1`); a job with a `lane` runs inside that profile's Cargo lane before its passes. */
export type NativeBuildJobV1 = Readonly<{ id: string; cwd: string; command: readonly string[]; after: readonly string[]; profile: string; target: string; workerProtocol: "jobserver" | "reserved" | "exclusive"; lane?: string; environment?: Readonly<Record<string, string>> }>;

/** 🧾️ One job of a product's native build pipeline declaration (`PipelineJobV1`). */
export type NativeBuildPipelineJobV1 = Readonly<{ id: string; root: string; command: readonly string[]; after: readonly string[]; lane?: string; profile: string; target: string; workerProtocol: "jobserver" | "reserved" | "exclusive"; policies: readonly ("process" | "cargo" | "wasm")[]; task?: string }>;

/** 🗂️ A product's native build pipeline declaration (`PipelineV1`): build prerequisites and the jobs the driver runs beside the component passes. */
export type NativeBuildPrimaryGroupV1 = Readonly<{workspace:string;mode:"prototype"|"release";lean:boolean;members:readonly string[]}>;

/** 🧩️ One Cargo pass of the release plan that a graph task realises (`PipelinePassV1`): its workspace manifest, the plugin ids it compiles and the task. */
export type NativeBuildPipelinePassV1 = Readonly<{ workspace: string; components: readonly string[]; task: string }>;
export type NativeBuildPipelineV1 = Readonly<{ prerequisites: readonly string[]; jobs: readonly NativeBuildPipelineJobV1[]; passes?: readonly NativeBuildPipelinePassV1[]; primaryGroups?: readonly NativeBuildPrimaryGroupV1[]; serialPassFallback?: true; stageAfter?: Readonly<Record<string, readonly string[]>> }>;

/** 🗺️ Every Cargo pass and job one native build driver owns (`NativeBuildPlanV1`). */
export type NativeBuildPlanV1 = Readonly<{ version: 1; passes: readonly NativeBuildPassV1[]; jobs?: readonly NativeBuildJobV1[]; stageAfter?: Readonly<Record<string, readonly string[]>> }>;

/** 🧮️ Counts selected component packages and prerequisite jobs once for the release deadline. */
export function nativeReleaseWorkUnitsV1(plan: NativeBuildPlanV1): number {
  const units = plan.passes.reduce((total, pass) => total + pass.packages.length, plan.jobs?.length ?? 0);
  if (validateJsonSchemaSubset(schema.definitions.ReleaseWorkUnitsV1, units).length) throw Error("Valid native release work count required");
  return units;
}

/** 🌡️ A warm generation reuses the shared compiler store and stage cache; a fresh one compiles cold into a new generation directory with its own stage cache. */
export type NativeBuildGenerationKindV1 = "warm" | "fresh";

/** 🔨️ Where one driver run compiles, logs, caches stages and reports. */
export type NativeBuildGenerationV1 = Readonly<{ kind: NativeBuildGenerationKindV1; root: string; target: string; build: string; report: string; logs: string; jobserver: string; stages: string }>;

/** 🛂️ Admits a native build pipeline declaration against the first-party schema, with unique job ids and lane jobs named only once. */
export function admitNativeBuildPipelineV1(value: unknown): NativeBuildPipelineV1 {
  const errors = validateJsonSchemaSubset(schema.definitions.PipelineV1, value, schema);
  if (errors.length) throw Error(`Invalid native build pipeline: ${errors.join("; ")}`);
  const pipeline = value as NativeBuildPipelineV1;
  if (new Set(pipeline.jobs.map((job) => job.id)).size !== pipeline.jobs.length) throw Error("Invalid native build pipeline: duplicate job id");
  const passes = pipeline.passes ?? [];
  if (new Set(passes.map((pass) => pass.task)).size !== passes.length) throw Error("Invalid native build pipeline: duplicate pass task");
  if (new Set(passes.map((pass) => pass.workspace)).size !== passes.length) throw Error("Invalid native build pipeline: duplicate pass workspace");
  if (new Set(passes.flatMap((pass) => pass.components)).size !== passes.reduce((total, pass) => total + pass.components.length, 0)) throw Error("Invalid native build pipeline: component named by two passes");
  return pipeline;
}

/** 🧲️ Admits only a plan that satisfies the first-party schema and names every pass, package and job once. */
export function admitNativeBuildPlanV1(value: unknown): NativeBuildPlanV1 {
  const errors = validateJsonSchemaSubset(schema, value);
  if (errors.length) throw Error(`Invalid native build plan: ${errors.join("; ")}`);
  const plan = value as NativeBuildPlanV1;
  if (new Set(plan.passes.map((pass) => pass.id)).size !== plan.passes.length) throw Error("Invalid native build plan: duplicate pass id");
  for (const pass of plan.passes) if (new Set(pass.packages.map((row) => row.name)).size !== pass.packages.length) throw Error(`Invalid native build plan: duplicate package in ${pass.id}`);
  if (new Set((plan.jobs ?? []).map((job) => job.id)).size !== (plan.jobs ?? []).length) throw refuseNativeBuildV1("invalid","component-pass.invalid-native-build-plan-duplicate-job-id");
  const jobs = new Set((plan.jobs ?? []).map(job => `job:${job.id}`));
  for (const dependency of Object.values(plan.stageAfter ?? {}).flat()) if (dependency.startsWith("job:") && !jobs.has(dependency)) throw refuseNativeBuildV1("invalid","component-pass.invalid-native-build-plan-unknown-stage-dependency",{dependency:String(dependency)});
  return plan;
}

/** 🕸️ The pipeline the driver itself runs once the graph has realised its jobs and passes: every job that names a `task` is removed together with each `job:` completion that names it, because the orchestrator target depends on that task and the scheduler ran it before the driver started; jobs without a task, and every other completion, stay as authored. The `passes` are the graph's business and are not part of what the driver runs.
 * @see ../🧬️schema/🔣️.json */
export function graphRealisedPipelineV1(declared: NativeBuildPipelineV1): NativeBuildPipelineV1 {
  const pipeline = admitNativeBuildPipelineV1(declared), realised = new Set(pipeline.jobs.filter((job) => job.task !== undefined).map((job) => `job:${job.id}`));
  if (!realised.size && pipeline.passes === undefined) return pipeline;
  const open = (names: readonly string[]): readonly string[] => names.filter((name) => !realised.has(name));
  const stages = Object.entries(pipeline.stageAfter ?? {}).map(([stage, names]) => [stage, open(names)] as const).filter(([, names]) => names.length);
  const { stageAfter: _declared, passes: _passes, ...rest } = pipeline;
  return admitNativeBuildPipelineV1({ ...rest, jobs: pipeline.jobs.filter((job) => job.task === undefined).map((job) => ({ ...job, after: open(job.after) })), ...(stages.length ? { stageAfter: Object.fromEntries(stages) } : {}) });
}

/** 🧮️ The work the driver keeps once the graph has realised the pipeline: the pipeline of {@link graphRealisedPipelineV1} and the `components` that no pass task compiles. `idle` is true when nothing is left for the driver (no job and no component), so a release whose every job and pass is a graph task never starts one. A pipeline that declares passes needs the explicit component selection, because only then the components a pass realises can be subtracted.
 * @see ../🧬️schema/🔣️.json */
export function graphRealisedWorkV1(declared: NativeBuildPipelineV1, components?: ReadonlySet<string>): Readonly<{ pipeline: NativeBuildPipelineV1; components: ReadonlySet<string> | undefined; idle: boolean }> {
  const pipeline = graphRealisedPipelineV1(declared), passes = admitNativeBuildPipelineV1(declared).passes ?? [];
  if (!passes.length) return Object.freeze({ pipeline, components, idle: false });
  if (components === undefined) throw Error("Invalid native build pipeline: passes need an explicit component selection");
  const taken = new Set(passes.flatMap((pass) => pass.components)), unknown = [...taken].filter((id) => !components.has(id));
  if (unknown.length) throw Error(`Invalid native build pipeline: pass components outside the selection: ${unknown.join(", ")}`);
  const rest = new Set([...components].filter((id) => !taken.has(id)));
  return Object.freeze({ pipeline, components: rest, idle: !rest.size && !pipeline.jobs.length });
}
