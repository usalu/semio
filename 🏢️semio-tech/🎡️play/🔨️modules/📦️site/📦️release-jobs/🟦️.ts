import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { admitNativeBuildPipelineV1, graphRealisedWorkV1, type NativeBuildPipelineV1 } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass/📋️contract/🟦️.ts";

/** 🧵️ A graph task of the release as its owning project declares it. */
export type PlayReleaseTaskV1 = Readonly<{ task: string; project: string; target: string; projectRoot: string; cwd: string; command: readonly string[]; cache: boolean; outputs: readonly string[]; dependsOn: readonly string[] }>;

/** 🧵️ One release job and the graph task that realises it, read from the project that owns the task. */
export type PlayReleaseJobTaskV1 = PlayReleaseTaskV1 & Readonly<{ job: string }>;

/** 🧩️ One Cargo pass of the release plan and the graph task that realises it, read from the project that owns the task: the components it compiles and the workspace it compiles them in. */
export type PlayReleasePassTaskV1 = PlayReleaseTaskV1 & Readonly<{ workspace: string; components: readonly string[] }>;

/** 🪢️ What the driver still has to do once the graph ran: the realised pipeline and the components no pass task compiled. */
export type PlayReleaseDriveV1 = Readonly<{ pipeline: NativeBuildPipelineV1; components: ReadonlySet<string> | undefined }>;

/** 🪢️ The two effects of one release: the driver that compiles what the graph did not, and the publication of the page cohort. */
export type PlayReleasePortsV1<T> = Readonly<{ drive(work: PlayReleaseDriveV1): Promise<void>; publish(): Promise<T> }>;

const words = (command: string): string[] => [...command.matchAll(/"([^"]*)"|(\S+)/gu)].map(match => match[1] ?? match[2]!);

function ownerProjectV1(repoRoot: string, root: string): string {
  for (let directory = resolve(repoRoot, root); directory.startsWith(resolve(repoRoot)); directory = dirname(directory)) {
    const file = join(directory, "📋️project.json");
    if (existsSync(file)) return file;
  }
  throw new Error(`Release job root has no owning project: ${root}`);
}

function taskOfV1(repoRoot: string, file: string, task: string, subject: string): PlayReleaseTaskV1 {
  const project = JSON.parse(readFileSync(file, "utf8")), cut = task.lastIndexOf(":"), name = task.slice(0, cut), target = task.slice(cut + 1), declaration = project.targets?.[target];
  if (project.name !== name || !declaration) throw new Error(`Release ${subject} names task ${task} that its owning project ${project.name} does not declare`);
  const projectRoot = dirname(file), replace = (path: string): string => path.replace("{projectRoot}", projectRoot).replace("{workspaceRoot}", resolve(repoRoot)), cwd = declaration.options?.cwd;
  return Object.freeze({ task, project: name, target, projectRoot, cwd: cwd === undefined || cwd === "{projectRoot}" ? projectRoot : resolve(repoRoot, cwd), command: Object.freeze(words(declaration.options?.command ?? "")), cache: declaration.cache === true, outputs: Object.freeze((declaration.outputs ?? []).map(replace)), dependsOn: Object.freeze([...(declaration.dependsOn ?? [])]) });
}

/** 🧭️ Resolves the task of every release job that names one against the target its owning project declares. */
export function playReleaseJobTasksV1(repoRoot: string, declared: NativeBuildPipelineV1): readonly PlayReleaseJobTaskV1[] {
  return admitNativeBuildPipelineV1(declared).jobs.flatMap(job => job.task === undefined ? [] : [Object.freeze({ job: job.id, ...taskOfV1(repoRoot, ownerProjectV1(repoRoot, job.root), job.task, `job ${job.id}`) })]);
}

/** 🧭️ Resolves the task of every release pass against the target the release project (`projectRoot`, the project that declares the pipeline) declares. */
export function playReleasePassTasksV1(repoRoot: string, projectRoot: string, declared: NativeBuildPipelineV1): readonly PlayReleasePassTaskV1[] {
  return (admitNativeBuildPipelineV1(declared).passes ?? []).map(pass => Object.freeze({ workspace: pass.workspace, components: pass.components, ...taskOfV1(repoRoot, join(projectRoot, "📋️project.json"), pass.task, `pass ${pass.workspace}`) }));
}

/** 🪪️ Lists every declared output of a release job task that is absent: the task has not run, or its restore failed. */
export function missingPlayReleaseJobOutputsV1(repoRoot: string, declared: NativeBuildPipelineV1): readonly Readonly<{ job: string; path: string }>[] {
  return playReleaseJobTasksV1(repoRoot, declared).flatMap(row => row.outputs.filter(path => !existsSync(path)).map(path => ({ job: row.job, path })));
}

/** 🪪️ Lists every declared output of a release pass task that is absent: the task has not run, or its restore failed. */
export function missingPlayReleasePassOutputsV1(repoRoot: string, projectRoot: string, declared: NativeBuildPipelineV1): readonly Readonly<{ job: string; path: string }>[] {
  return playReleasePassTasksV1(repoRoot, projectRoot, declared).flatMap(row => row.outputs.filter(path => !existsSync(path)).map(path => ({ job: `pass ${row.target}`, path })));
}

/** 🎬️ One release: every release job and every component pass ran as a graph task before this started, so the outputs they declare must exist; the driver then runs only what no task realised (jobs without a task, components no pass names, and nothing at all when the graph realised everything), and the pages are assembled from what the tasks and the driver published. */
export async function orchestratePlayReleaseV1<T>(repoRoot: string, projectRoot: string, declared: NativeBuildPipelineV1, components: ReadonlySet<string>, ports: PlayReleasePortsV1<T>): Promise<T> {
  const pipeline = admitNativeBuildPipelineV1(declared), missing = [...missingPlayReleaseJobOutputsV1(repoRoot, pipeline), ...missingPlayReleasePassOutputsV1(repoRoot, projectRoot, pipeline)];
  if (missing.length) throw new Error(`Release outputs missing, run the release through its graph (repo run <project>:build): ${missing.slice(0, 8).map(row => `${row.job} ${row.path}`).join(", ")}${missing.length > 8 ? ", ..." : ""}`);
  const work = graphRealisedWorkV1(pipeline, components);
  if (!work.idle) await ports.drive({ pipeline: work.pipeline, components: work.components });
  return ports.publish();
}
