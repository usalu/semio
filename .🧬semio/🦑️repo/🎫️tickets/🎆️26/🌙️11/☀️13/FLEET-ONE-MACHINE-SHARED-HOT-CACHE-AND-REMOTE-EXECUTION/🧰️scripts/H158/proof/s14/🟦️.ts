import { testLevelAtLeast } from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
/**
 * 🚧️ Workspace-negation closure: Nx subtracts a task's `!{workspaceRoot}/…` negations only from the workspace positives of its
 * expanded inputs; with none, the negation plans every other workspace file and the task hashes the whole repository. The vectors
 * pin that rule against Nx's own hash planner in a throwaway workspace (third-party oracle); nx.json, every 📋️project.json and
 * every named input the plugin derives must be closed.
 * @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧫️fixtures/⚡️workspace-negation-closure/🔣️.json
 * @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs
 */
import { expect, test } from "bun:test";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import Ajv from "ajv";

import { cacheInternals, libraryBootstrap } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs";
import { withImportEdgeDatasetV1 } from "../s9/🟦️.ts";

type Inputs = readonly unknown[];
type NamedInputs = Readonly<Record<string, Inputs>>;
type Case = Readonly<{ id: string; namedInputs: Readonly<Record<string, readonly string[]>>; closed: boolean; planned: readonly string[] }>;
type Vector = Readonly<{ version: 1; projectRoot: string; files: readonly string[]; cases: readonly Case[] }>;
type Project = Readonly<{ namedInputs?: NamedInputs; targets?: Readonly<Record<string, Readonly<{ inputs?: Inputs }>>> }>;

const root = resolve("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/⚡️workspace-negation-closure", "../../../../../../..");
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const vector = JSON.parse(readFileSync(join(root, library, "🧪️tests/🧫️fixtures/⚡️workspace-negation-closure/🔣️.json"), "utf8")) as Vector;

const nxJson = JSON.parse(readFileSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H158/proof/s0/nx.json", "utf8")) as Project;
const projectFiles = () => execFileSync("git", ["ls-files", "-z", "*📋️project.json"], { cwd: root, encoding: "utf8", maxBuffer: 1 << 26 }).split("\0").filter(Boolean);

/** 🪞️ Copies each project manifest and the Cargo manifests beside it from the checkout into a source directory held by a genuine Original dataset, so derivation reads the checkout's authored project files while its graph facts are written under the dataset's writer custody and never into the checkout. */
function copyProjectFiles(source: string, paths: readonly string[]): void {
  for (const path of paths) for (const name of [path, join(path.includes("/") ? dirname(path) : ".", "Cargo.toml"), join(path.includes("/") ? dirname(path) : ".", "Cargo.lock")]) {
    if (!existsSync(join(root, name))) continue;
    mkdirSync(dirname(join(source, name)), { recursive: true });
    copyFileSync(join(root, name), join(source, name));
  }
}

/** 🧮️ The file sets one input list hashes for its own project, named references expanded (project first, then the workspace). */
function filesets(inputs: Inputs, named: NamedInputs, seen: ReadonlySet<string> = new Set()): string[] {
  return inputs.flatMap((input) => typeof input !== "string" || input.startsWith("^") ? [] : input.includes("{") ? [input] : seen.has(input) || !named[input] ? [] : filesets(named[input]!, named, new Set([...seen, input])));
}

/** 🔒️ Closed: the expanded list carries no workspace negation, or at least one workspace positive it subtracts from. */
function closed(inputs: Inputs, named: NamedInputs): boolean {
  const sets = filesets(inputs, named);
  return !sets.some((set) => set.startsWith("!{workspaceRoot}/")) || sets.some((set) => set.startsWith("{workspaceRoot}/"));
}

/** 🔍️ Every input list of one project (its named inputs and its targets' inline inputs) that is not closed. */
function openLists(owner: string, project: Project): string[] {
  const named = { ...nxJson.namedInputs, ...project.namedInputs };
  const lists = [...Object.entries(project.namedInputs ?? {}).map(([name, inputs]) => [`${owner} namedInputs.${name}`, inputs] as const), ...Object.entries(project.targets ?? {}).flatMap(([name, target]) => target.inputs ? [[`${owner} targets.${name}.inputs`, target.inputs] as const] : [])];
  return lists.filter(([, inputs]) => !closed(inputs, named)).map(([label]) => label);
}

/** 🧭️ Nx's own hash planner (third-party oracle) built from the declared project graph of one case, not discovered through the semio plugin (which needs the repository's graph storage owner): the files its `subject` target plans in a throwaway workspace. */
function planned(testCase: Case): string[] {
  const workspace = mkdtempSync(join(tmpdir(), "semio-negation-closure-")), data = mkdtempSync(join(tmpdir(), "semio-negation-closure-nx-"));
  try {
    for (const file of ["nx.json", ...vector.files]) {
      mkdirSync(dirname(join(workspace, file)), { recursive: true });
      writeFileSync(join(workspace, file), file === "package.json" ? '{ "name": "semio-negation-closure", "private": true }' : file.endsWith(".json") ? "{}" : file);
    }
    const projectJson = `${vector.projectRoot}/project.json`;
    writeFileSync(join(workspace, projectJson), JSON.stringify({ name: "subject", namedInputs: testCase.namedInputs, targets: { subject: { command: "true", cache: true, inputs: ["subject"] } } }));
    const inspector = JSON.stringify(Bun.resolveSync("nx/src/hasher/hash-plan-inspector", "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/⚡️workspace-negation-closure")), graph = JSON.stringify({ nodes: { subject: { name: "subject", type: "lib", data: { root: vector.projectRoot, namedInputs: testCase.namedInputs, targets: { subject: { executor: "nx:run-commands", options: { command: "true" }, cache: true, inputs: ["subject"] } } } } }, dependencies: { subject: [] }, externalNodes: {} });
    const script = `const { HashPlanInspector } = await import(${inspector}); const planner = new HashPlanInspector(${graph}, process.cwd(), {}); await planner.init(); console.log(JSON.stringify(planner.inspectHashPlan(["subject"], ["subject"], undefined, {}, {}, true)["subject:subject"]));`;
    const output = execFileSync(process.execPath, ["-e", script], { cwd: workspace, encoding: "utf8", env: { ...process.env, NX_DAEMON: "false", NX_NO_CLOUD: "true", NX_WORKSPACE_DATA_DIRECTORY: data } });
    const plan = JSON.parse(output.trim().split("\n").at(-1)!) as string[];
    return [...new Set(plan.filter((item) => item.startsWith("file:")).map((item) => item.slice(5)))].filter((file) => file !== "nx.json" && file !== projectJson).sort();
  } finally {
    rmSync(workspace, { recursive: true, force: true });
    rmSync(data, { recursive: true, force: true });
  }
}

test("Nx subtracts a workspace negation only from the workspace positives of the expanded inputs", () => {
  
  expect(vector["version"]).toEqual(1);
  for (const testCase of vector.cases) {
    expect(closed(testCase.namedInputs.subject!, testCase.namedInputs), testCase.id).toBe(testCase.closed);
    expect(planned(testCase), testCase.id).toEqual([...testCase.planned].sort());
  }
}, 120_000);

test("nx.json and every 📋️project.json declare only closed input lists", () => {
  const projects = projectFiles();
  expect(projects.length).toBeGreaterThan(0);
  expect([...openLists("nx.json", { namedInputs: nxJson.namedInputs }), ...projects.flatMap((path) => openLists(path, JSON.parse(readFileSync(join(root, path), "utf8"))))]).toEqual([]);
});

test("the workspace-root project's derived named inputs are closed", async () => {
  await libraryBootstrap;
  await withImportEdgeDatasetV1("negation-closure-root", async (source) => {
    copyProjectFiles(source, ["📋️project.json"]);
    expect(openLists("derived .", { namedInputs: await cacheInternals.projectInputs(JSON.parse(readFileSync(join(source, "📋️project.json"), "utf8")), ".", source, new Map()) })).toEqual([]);
  });
}, 60_000);

test.if(testLevelAtLeast("long"))("every named input the plugin derives for a project is closed", async () => {
  await libraryBootstrap;
  const paths = projectFiles();
  await withImportEdgeDatasetV1("negation-closure-projects", async (source) => {
    copyProjectFiles(source, paths);
    const facts = new Map(), open = [];
    for (const path of paths) {
      const projectRoot = path.includes("/") ? dirname(path) : ".";
      open.push(...openLists(`derived ${projectRoot}`, { namedInputs: await cacheInternals.projectInputs(JSON.parse(readFileSync(join(source, path), "utf8")), projectRoot, source, facts) }));
    }
    expect(open).toEqual([]);
  });
}, 600_000);
