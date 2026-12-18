import { test, expect } from "bun:test";
import Ajv from "ajv";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { componentPassInvocationArgumentsV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📋️contract/🟦️.ts";
import corpus from "./🔣️.json";
import schema from "../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json";
import { admitNativeBuildPipelineV1, graphRealisedPipelineV1, graphRealisedWorkV1, type NativeBuildPipelineV1 } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass/📋️contract/🟦️.ts";
import { publishPlayPages } from "../../🔨️modules/📦️site/📄pages/🟦️.ts";
import { componentWorkspacesV1, nativeBuildPipelinePlanV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
import { playRuntimeComponentIds } from "../../🔨️modules/🧩️runtime/🟦️.ts";
import { missingPlayReleaseJobOutputsV1, missingPlayReleasePassOutputsV1, orchestratePlayReleaseV1, playReleaseJobTasksV1, playReleasePassTasksV1 } from "../../🔨️modules/📦️site/📦️release-jobs/🟦️.ts";

/** 🎞️ The play release graph: the 14 release jobs are graph tasks of their owning projects with declared outputs and cache flags, the thin `build` depends on all of them and the prerequisites, and the orchestration assembles the same `dist` file list as running every job inside the driver. The language-neutral corpus (`🔣️.json`) is checked here, by Ajv over the closed schema, and by the independent Python model. */
const repository = resolve(import.meta.dir, "../../../..");
const projectFile = (directory: string): string => join(directory, readdirSync(directory).find(name => name.endsWith("project.json"))!);
const play = JSON.parse(readFileSync(projectFile(resolve(import.meta.dir, "../..")), "utf8"));
const declared = play.targets.build.metadata.semio.release as NativeBuildPipelineV1;
const taskId = (project: string, reference: string): string => reference.includes(":") ? reference : `${project}:${reference}`;
const closure = (rows: ReadonlyMap<string, readonly string[]>, start: string): Set<string> => {
  const seen = new Set<string>(), visit = (id: string): void => { for (const next of rows.get(id) ?? []) if (!seen.has(next)) { seen.add(next); visit(next); } };
  visit(start);
  return seen;
};

test("every release job is a graph task of its owning project with declared outputs and the expected cache flag", () => {
  const jobs = playReleaseJobTasksV1(repository, declared);
  expect(declared.jobs.map(job => job.id)).toEqual(corpus.jobs.map(row => row.id));
  expect(jobs.map(row => row.task)).toEqual(corpus.jobs.map(row => row.task));
  for (const row of corpus.jobs) {
    const task = jobs.find(candidate => candidate.job === row.id)!, job = declared.jobs.find(candidate => candidate.id === row.id)!;
    expect(task.cache, row.id).toBe(row.cache);
    expect(task.outputs.map(path => path.replace(task.projectRoot, "{projectRoot}").replace(resolve(repository), "{workspaceRoot}")), row.id).toEqual(row.outputs);
    expect(task.outputs.length, row.id).toBeGreaterThan(0);
    expect(task.dependsOn.map(reference => taskId(task.project, reference)), row.id).toEqual(row.requires);
    const script = (words: readonly string[], cwd: string): string[] => [resolve(cwd, words[1]!), ...words.slice(2)];
    expect(script(task.command, task.cwd), row.id).toEqual(script(job.command, resolve(repository, job.root)));
  }
});

test("build is the thin final task: it depends on the 14 job tasks, the 28 pass tasks and the prerequisites, and the graph keeps every pre-graph ordering", () => {
  const build = play.targets[corpus.build.target], tasks = corpus.jobs.map(row => row.task), passTasks = corpus.passes.rows.map(row => row.task);
  expect(build.cache).toBe(corpus.build.cache);
  expect(declared.prerequisites).toEqual(corpus.build.prerequisites);
  expect([...build.dependsOn].sort()).toEqual([...tasks, ...passTasks, ...corpus.build.prerequisites].sort());
  expect(play.targets[corpus.acceptReleaseNorms].dependsOn).toEqual(expect.arrayContaining([...tasks, ...passTasks, ...corpus.build.prerequisites]));
  const owners = new Map(playReleaseJobTasksV1(repository, declared).map(row => [row.task, row])), edges = new Map([...owners].map(([id, row]) => [id, row.dependsOn.map(reference => taskId(row.project, reference))]));
  for (const job of declared.jobs) for (const after of job.after) {
    const before = declared.jobs.find(candidate => `job:${candidate.id}` === after)!, dropped = corpus.droppedOrdering.some(row => row.job === job.id && row.after === after);
    expect(closure(edges, job.task!).has(before.task!), `${job.id} after ${after}`).toBe(!dropped);
  }
});

test("the driver runs no job and no pass once the graph realises them, and its pipeline stays admitted", () => {
  const ajv = new Ajv({ strict: false });
  ajv.compile(schema);
  const valid = ajv.compile({ $ref: schema.$id + "#/definitions/PipelineV1" }), realised = graphRealisedPipelineV1(declared);
  expect(valid(declared)).toBe(true);
  expect(valid(realised)).toBe(true);
  expect(realised.jobs).toEqual([]);
  expect(realised.passes).toBeUndefined();
  expect(realised.stageAfter).toBeUndefined();
  expect(realised.prerequisites).toEqual(declared.prerequisites);
  expect(admitNativeBuildPipelineV1(realised)).toBe(realised);
});

test("the driver plans the same component passes with no job and no stage wait once the graph realises the jobs", () => {
  const workspace = repository, components = new Set(playRuntimeComponentIds()), before = nativeBuildPipelinePlanV1(workspace, declared, "release", components).plan, after = nativeBuildPipelinePlanV1(workspace, graphRealisedPipelineV1(declared), "release", components).plan;
  expect(before.jobs?.length).toBe(14);
  expect(Object.values(before.stageAfter ?? {}).flat().every(name => name.startsWith("job:"))).toBe(true);
  expect(after.jobs).toEqual([]);
  expect(after.stageAfter).toBeUndefined();
  expect(after.passes).toEqual(before.passes);
  expect(after.passes.length).toBeGreaterThan(0);
}, 300_000);

const playRoot = resolve(import.meta.dir, "../..");
const rel = (path: string): string => relative(repository, path).split("\\").join("/");

test("the 28 declared passes are exactly the Cargo passes the release planner makes, one task each", () => {
  const components = new Set(playRuntimeComponentIds()), plan = nativeBuildPipelinePlanV1(repository, declared, "release", components).plan, workspaces = componentWorkspacesV1(repository);
  const planned = plan.passes.map(pass => { const workspace = workspaces.find(row => row.manifest === pass.manifest)!; return { workspace: rel(pass.manifest), components: pass.packages.map(row => workspace.pluginIds[row.name]!).sort() }; });
  expect(corpus.passes.rows.length).toBe(28);
  expect(corpus.passes.components).toBe(components.size);
  expect(planned).toEqual(corpus.passes.rows.map(row => ({ workspace: row.workspace, components: row.components })));
  expect((declared.passes ?? []).map(pass => ({ workspace: pass.workspace, components: pass.components, task: pass.task }))).toEqual(corpus.passes.rows.map(row => ({ workspace: row.workspace, components: row.components, task: row.task })));
  expect(new Set(corpus.passes.rows.flatMap(row => row.components))).toEqual(components);
  expect(new Set(corpus.passes.rows.map(row => row.target)).size).toBe(28);
}, 300_000);

test("every component pass is a cached graph task of the play project with a store receipt and the job tasks its stages consume", () => {
  const tasks = playReleasePassTasksV1(repository, playRoot, declared), policy = JSON.parse(readFileSync(join(repository, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"), "utf8")).toolchains.cargo;
  const stageJobs = [...new Set(Object.values(declared.stageAfter ?? {}).flat())].map(name => declared.jobs.find(job => `job:${job.id}` === name)!.task!);
  expect(tasks.map(row => row.task)).toEqual(corpus.passes.rows.map(row => row.task));
  expect(corpus.passes.stageJobs.slice().sort()).toEqual(stageJobs.slice().sort());
  const named = play.namedInputs.componentPassSources as unknown[];
  for (const name of [...policy.environment, corpus.passes.generation]) expect(named, name).toContainEqual({ env: name });
  for (const command of policy.commands) expect(named, command).toContainEqual({ runtime: command });
  expect(named).toContain("sharedGlobals");
  for (const row of corpus.passes.rows) {
    const task = tasks.find(candidate => candidate.target === row.target)!, target = play.targets[row.target];
    expect(task.cache, row.target).toBe(row.cache);
    expect(task.outputs.map(path => path.replace(task.projectRoot, "{projectRoot}")), row.target).toEqual(row.outputs);
    expect(task.dependsOn, row.target).toEqual([...corpus.passes.stageJobs, ...corpus.passes.prerequisites, ...corpus.passes.tools]);
    expect(task.command.slice(0, 1).concat(task.command.slice(2, 3)), row.target).toEqual(["repo", "pass"]);
    expect(resolve(task.cwd, task.command[1]!), row.target).toBe(resolve(repository, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts"));
    expect(componentPassInvocationArgumentsV1(task.command.slice(3)), row.target).toEqual({ workspace: row.workspace, components: row.components });
    expect(target.inputs, row.target).toEqual(["componentPassSources", { dependentTasksOutputFiles: "**/*" }]);
    expect(target.metadata.semio.componentPassV1, row.target).toEqual({ version: 1, workspace: row.workspace });
    expect(target.metadata.semio.cache.class, row.target).toBe("deterministic");
    expect(existsSync(join(repository, row.workspace)), row.workspace).toBe(true);
    for (const job of stageJobs) expect(task.dependsOn, `${row.target} ${job}`).toContain(job);
    for (const name of corpus.build.prerequisites) expect(task.dependsOn, `${row.target} ${name}`).toContain(name);
  }
});

test("the driver keeps nothing once every pass is a graph task, and keeps the components of a pass that is not", () => {
  const components = new Set(playRuntimeComponentIds()), all = graphRealisedWorkV1(declared, components);
  expect(all.idle).toBe(true);
  expect(all.components?.size).toBe(0);
  expect(all.pipeline.jobs).toEqual([]);
  const open = corpus.passes.rows[3]!, partial = graphRealisedWorkV1({ ...declared, passes: declared.passes!.filter(pass => pass.task !== open.task) }, components);
  expect(partial.idle).toBe(false);
  expect([...partial.components!].sort()).toEqual(open.components.slice().sort());
  expect(() => graphRealisedWorkV1(declared)).toThrow(/explicit component selection/);
});

const siteFiles = (directory: string, base = directory): string[] => readdirSync(directory).sort().flatMap(name => { const path = join(directory, name); return statSync(path).isDirectory() ? siteFiles(path, base) : [relative(base, path).split("\\").join("/")]; });

function mirror(root: string): void {
  for (const row of playReleaseJobTasksV1(repository, declared)) { const target = join(root, relative(repository, row.projectRoot)), file = projectFile(row.projectRoot); mkdirSync(target, { recursive: true }); cpSync(file, join(target, file.slice(row.projectRoot.length + 1))); }
}

async function release(mode: "graph" | "driver"): Promise<{ files: string[]; jobsDriven: number; componentsDriven: number; order: string[] }> {
  const root = mkdtempSync(join(tmpdir(), "play-release-")), ran = new Set<string>(), passesRan = new Set<string>(), order: string[] = [], mirrored = join(root, relative(repository, playRoot));
  try {
    mirror(root);
    const { passes: _passes, ...withoutPasses } = declared, pipeline: NativeBuildPipelineV1 = mode === "graph" ? declared : { ...withoutPasses, jobs: declared.jobs.map(({ task: _task, ...job }) => job) };
    const write = (output: string): void => { if (output.endsWith(".json")) { mkdirSync(dirname(output), { recursive: true }); writeFileSync(output, "{}\n"); } else mkdirSync(output, { recursive: true }); };
    const run = (id: string): void => { for (const output of playReleaseJobTasksV1(root, declared).find(row => row.job === id)!.outputs) write(output); ran.add(id); order.push(id); };
    const runPass = (target: string): void => { for (const output of playReleasePassTasksV1(root, mirrored, declared).find(row => row.target === target)!.outputs) write(output); passesRan.add(target); order.push(target); };
    let jobsDriven = 0, componentsDriven = 0;
    if (mode === "graph") {
      const jobs = playReleaseJobTasksV1(root, declared), passes = playReleasePassTasksV1(root, mirrored, declared), rows = [...jobs.map(row => ({ id: row.job, kind: "job" as const, row })), ...passes.map(row => ({ id: row.target, kind: "pass" as const, row }))];
      const edges = new Map(rows.map(({ row }) => [row.task, row.dependsOn.map(reference => taskId(row.project, reference))])), pending = new Set(rows.map(({ row }) => row.task));
      while (pending.size) { const ready = [...pending].filter(id => (edges.get(id) ?? []).every(next => !pending.has(next))); expect(ready.length).toBeGreaterThan(0); for (const id of ready) { const row = rows.find(candidate => candidate.row.task === id)!; if (row.kind === "job") run(row.id); else runPass(row.id); pending.delete(id); } }
    }
    const publish = async (): Promise<string> => {
      const site = join(root, "site"), pages = join(root, "pages");
      mkdirSync(site, { recursive: true });
      const put = (file: string, text: string): void => { mkdirSync(dirname(join(site, file)), { recursive: true }); writeFileSync(join(site, file), text); };
      for (const id of ran) for (const file of (corpus.dist.contributions as Record<string, string[]>)[id] ?? []) put(file, id);
      for (const target of passesRan) for (const file of (corpus.dist.passContributions as Record<string, string[]>)[target] ?? []) put(file, target);
      publishPlayPages(site, pages, corpus.dist.apex);
      return JSON.stringify(siteFiles(pages));
    };
    const components = new Set(playRuntimeComponentIds());
    const files = JSON.parse(await orchestratePlayReleaseV1(root, mirrored, pipeline, components, { drive: async work => { for (const job of work.pipeline.jobs) { jobsDriven++; run(job.id); } for (const row of corpus.passes.rows) if (row.components.some(id => work.components?.has(id))) { componentsDriven += row.components.filter(id => work.components?.has(id)).length; for (const output of row.outputs) write(output.replace("{projectRoot}", mirrored)); passesRan.add(row.target); } }, publish }));
    return { files, jobsDriven, componentsDriven, order };
  } finally { rmSync(root, { recursive: true, force: true }); }
}

test("the orchestration assembles the same dist file list as compiling every job and component inside the driver", async () => {
  const driver = await release("driver"), graph = await release("graph");
  expect(driver.jobsDriven).toBe(14);
  expect(driver.componentsDriven).toBe(corpus.passes.components);
  expect(graph.jobsDriven).toBe(0);
  expect(graph.componentsDriven).toBe(0);
  expect(graph.files).toEqual(driver.files);
  expect(graph.files).toEqual(corpus.dist.expected);
  expect(graph.order.indexOf("bundle")).toBeGreaterThan(Math.max(...["flow-wasm", "surface-wasm", "editor-wasm", "graph-wasm", "puzzle-wasm", "map-tiles"].map(id => graph.order.indexOf(id))));
  const stages = ["describe-tool", "native-transpile", "font-assets", "fonts", "support"].map(id => graph.order.indexOf(id));
  for (const row of corpus.passes.rows) expect(graph.order.indexOf(row.target), row.target).toBeGreaterThan(Math.max(...stages));
  expect(graph.order.length).toBe(14 + 28);
}, 120_000);

test("a release whose job or pass tasks have not run is refused before the driver starts", async () => {
  const root = mkdtempSync(join(tmpdir(), "play-release-")), driven: string[] = [], mirrored = join(root, relative(repository, playRoot)), components = new Set(playRuntimeComponentIds());
  try {
    mirror(root);
    expect(missingPlayReleaseJobOutputsV1(root, declared).map(row => row.job)).toContain("bundle");
    expect(missingPlayReleasePassOutputsV1(root, mirrored, declared).length).toBe(28);
    await expect(orchestratePlayReleaseV1(root, mirrored, declared, components, { drive: async () => { driven.push("drive"); }, publish: async () => "digest" })).rejects.toThrow(/Release outputs missing/);
    expect(driven).toEqual([]);
    expect(existsSync(join(root, "site"))).toBe(false);
  } finally { rmSync(root, { recursive: true, force: true }); }
}, 120_000);
