/** 🔎️ Oracle adapter of the source-discovery case: Ajv judges the shared vector and the parameter declarations against the owner schemas, the TypeScript compiler API decides which sources import `bun:test` directly, fast-glob lists the physical source with the policy's exclusions and lodash folds the independent ownership, search and rebase models, so the dashboard's Rust crates are judged by readers that share no code with them.
 *
 * @see ./🥒️.feature
 * @see ./🦀️.rs
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import Ajv from "ajv";
import glob from "fast-glob";
import lodash from "lodash";
import * as ts from "typescript";
import { mkdirSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const VECTOR = "shared://🔎️source-discovery/🔣️.json";
const DASHBOARD = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard";
const EXTENSIONS = [".ts", ".tsx", ".js", ".jsx", ".mts", ".mjs"];

type Row = Record<string, any>;
type Project = { readonly id: string; readonly root: string };
type Corpus = Row & { readonly files: readonly Row[]; readonly projects: readonly Project[] };

/** 🧫️ The committed vector. */
function corpus(ctx: AdapterContext): Corpus {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTOR)));
}

/** 📐️ A schema document of the dashboard owner. */
function schema(ctx: AdapterContext, name: string): Row {
  return JSON.parse(readFileSync(join(ctx.repoRoot, DASHBOARD, "🧬️schema", name, "🔣️.json"), "utf8"));
}

/** 🎚️ The bounds the schema declares for discovery. */
const POLICIES = new Map<string, Row>();
function policy(ctx: AdapterContext): Row {
  if (!POLICIES.has(ctx.repoRoot)) POLICIES.set(ctx.repoRoot, schema(ctx, "🔎️source-discovery").$defs.Policy.const);
  return POLICIES.get(ctx.repoRoot)!;
}

/** ⚖️ Byte order of the UTF-8 text, the order the Rust crate sorts by. */
function byBytes(left: string, right: string): number {
  return Buffer.compare(Buffer.from(left), Buffer.from(right));
}

/** 📝️ Writes one file, creating its folders. */
function write(path: string, content: string): void {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
}

/** 🌳️ Materialises the vector's source tree and the outside tree a junction points to. */
function tree(ctx: AdapterContext, data: Corpus, name: string, extra: readonly string[] = []): string {
  const root = join(ctx.workDir, name);
  const outside = `${root}-outside`;
  for (const path of [root, outside]) rmSync(path, { recursive: true, force: true });
  for (const row of data.files) write(join(root, row.path), row.text);
  for (const path of extra) write(join(root, path), 'console.log("extra");');
  write(join(outside, "📜️script.ts"), "outside");
  write(join(outside, "nested", "📜️script.ts"), "outside nested owner");
  symlinkSync(outside, join(root, "app", "junction"), process.platform === "win32" ? "junction" : "dir");
  return root;
}

/** 🗂️ The physical source below a root, without the policy's excluded roots and directories and without links. */
function physical(ctx: AdapterContext, root: string): string[] {
  const limits = policy(ctx);
  return glob.sync("**/*", { cwd: root, dot: true, onlyFiles: true, followSymbolicLinks: false, ignore: [...limits.excludedDirectories.map((name: string) => `**/${name}/**`), ...limits.excludedRoots.map((excluded: string) => `${excluded}/**`)] });
}

/** 🏠️ The deepest registered project that contains the path. */
function ownerOf(projects: readonly Project[], path: string): Project | undefined {
  const candidates = projects.filter((project) => project.root === "." || path === project.root || path.startsWith(`${project.root}/`));
  return lodash.maxBy(candidates, (project) => (project.root === "." ? 0 : project.root.split("/").length));
}

/** 🔬️ Whether the TypeScript parser sees a direct runtime import of `bun:test`. */
function importsBunTest(path: string, text: string): boolean {
  const file = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, true);
  return file.statements.some((node) => ts.isImportDeclaration(node) && ts.isStringLiteral(node.moduleSpecifier) && node.moduleSpecifier.text === "bun:test" && !!node.importClause && !node.importClause.isTypeOnly && (!!node.importClause.name || (!!node.importClause.namedBindings && (ts.isNamespaceImport(node.importClause.namedBindings) || node.importClause.namedBindings.elements.some((element) => !element.isTypeOnly)))));
}

/** 🏷️ Which suggestion source a physical file belongs to. */
function kindOf(ctx: AdapterContext, root: string, path: string): string | undefined {
  const name = path.split("/").pop()!;
  if (name === "📜️script.ts") return "scripts";
  if (name.startsWith("tsconfig") && name.endsWith(".json")) return "configs";
  if (!EXTENSIONS.some((suffix) => name.endsWith(suffix))) return undefined;
  const text = readFileSync(join(root, path)).subarray(0, policy(ctx).maximumSourceBytes).toString("utf8");
  return importsBunTest(path, text) ? "tests" : undefined;
}

/** 🔎️ The independent reading of one suggestion request. */
function suggest(ctx: AdapterContext, root: string, projects: readonly Project[], source: string, scope: string | null, query: string): { values: string[]; projects: string[]; directories: string[]; truncated: boolean } {
  const limits = policy(ctx);
  const words = query.slice(0, limits.maximumQueryCharacters).split(/\s+/).filter(Boolean).slice(0, limits.maximumQueryWords).map((word) => word.toLowerCase());
  const limited = query.length > limits.maximumQueryCharacters || query.split(/\s+/).filter(Boolean).length > limits.maximumQueryWords;
  const accepts = (value: string, project: string) => words.every((word) => `${value} ${project}`.toLowerCase().includes(word));
  let rows: { value: string; project: string; directory: string }[];
  if (source === "projects") {
    rows = projects.filter((project) => accepts(project.id, project.id)).map((project) => ({ value: project.id, project: project.id, directory: project.root }));
  } else if (scope !== null && !projects.some((project) => project.id === scope)) {
    rows = [];
  } else {
    rows = physical(ctx, root).flatMap((path) => {
      const owner = ownerOf(projects, path);
      if (owner === undefined || (scope !== null && owner.id !== scope) || kindOf(ctx, root, path) !== source || !accepts(path, owner.id)) return [];
      return [{ value: path, project: owner.id, directory: owner.root }];
    });
  }
  const sorted = lodash.uniqBy(rows, (row) => `${row.value}\n${row.project}`).sort((left, right) => byBytes(left.value, right.value));
  const kept = sorted.slice(0, limits.maximumResults);
  return { values: kept.map((row) => row.value), projects: kept.map((row) => row.project), directories: kept.map((row) => row.directory), truncated: limited || sorted.length > limits.maximumResults };
}

/** 🛡️ Whether a source project root is a plain relative path inside the workspace. */
function plainRoot(path: string): boolean {
  return !/[\\:\u0000-\u001f\u007f]/.test(path) && !path.startsWith("/") && path.split("/").every((segment) => segment !== "..");
}

/** ✅️ Ajv judges the vector against the owner schema and every declaration against the registry schema. */
function judged(ctx: AdapterContext, data: Corpus): void {
  const owner = new Ajv({ strict: false });
  if (!owner.compile(schema(ctx, "🔎️source-discovery"))(data)) throw new Error("the shared vector does not satisfy the source discovery schema");
  const registry = schema(ctx, "🎮️registry");
  const declarations = new Ajv({ strict: false, allErrors: true });
  declarations.addSchema(registry);
  const parameter = declarations.getSchema(`${registry.$id}#/$defs/Parameter`)!;
  for (const row of data.declarations) if (parameter(row.parameter) !== row.accepted) throw new Error(`declaration ${JSON.stringify(row.parameter)} is ${row.accepted ? "refused" : "accepted"} by the registry schema`);
}

/** 🔍️ Searching the owner tree and the authored source. */
function search(ctx: AdapterContext) {
  const data = corpus(ctx);
  judged(ctx, data);
  const root = tree(ctx, data, "search");
  const cases = data.cases.map((row: Row, index: number) => {
    const found = suggest(ctx, root, data.projects, row.source, row.project, row.query);
    if (!lodash.isEqual(found.values, row.values)) throw new Error(`case ${index} finds ${JSON.stringify(found.values)}, the vector states ${JSON.stringify(row.values)}`);
    return { index, source: row.source, project: row.project, query: row.query, values: found.values, projects: found.projects, directories: found.directories };
  });
  for (const row of data.files) {
    if (row.kind !== "tests" && !row.path.includes("/🧪️tests/")) continue;
    if (importsBunTest(row.path, row.text) !== (row.kind === "tests")) throw new Error(`the TypeScript parser disagrees about ${row.path}`);
  }
  return { projection: { cases, tests: suggest(ctx, root, data.projects, "tests", null, "").values } };
}

/** 🧱️ Boundaries, limits and the plain roots a project may have. */
function boundaries(ctx: AdapterContext) {
  const data = corpus(ctx);
  const limits = policy(ctx);
  const root = tree(ctx, data, "boundaries");
  const listed = (scope: string | null) => suggest(ctx, root, data.projects, "scripts", scope, "").values;
  const accepted = data.rootPaths.map((row: Row) => {
    if (plainRoot(row.path) !== row.accepted) throw new Error(`root ${JSON.stringify(row.path)} is ${row.accepted ? "refused" : "accepted"} by the independent predicate`);
    return { path: row.path, accepted: plainRoot(row.path) };
  });
  const big = join(root, "app", "late.ts");
  write(big, `${" ".repeat(limits.maximumSourceBytes + 1)}import {test} from 'bun:test';`);
  const oversized = statSync(big).size > limits.maximumSourceBytes;
  const capped = tree(ctx, data, "capped", Array.from({ length: limits.maximumResults + 8 }, (_, index) => `app/many/n${String(index).padStart(3, "0")}/📜️script.ts`));
  const many = suggest(ctx, capped, data.projects, "scripts", "app", "many");
  const long = suggest(ctx, root, data.projects, "scripts", null, "app ".repeat(10000));
  return { projection: { scripts: listed(null), linkedValues: listed("linked"), appScripts: listed("app"), rootPaths: accepted, oversizedSourceTruncated: oversized, resultCap: many.values.length, resultsTruncated: many.truncated, queryTruncated: long.truncated } };
}

/** 🤝️ Subscriptions modelled as sets: cancelling one form leaves the others, a release forgets it and the index follows the files. */
function sharing(ctx: AdapterContext) {
  const data = corpus(ctx);
  const root = tree(ctx, data, "sharing");
  const subscribers = new Set<number>();
  const cancelled = new Set<number>();
  const subscribe = (form: number) => { subscribers.add(form); return cancelled.has(form); };
  const release = (form: number) => { subscribers.delete(form); cancelled.delete(form); };
  const cancel = (form: number) => { release(form); cancelled.add(form); };
  subscribe(100);
  subscribe(101);
  cancel(100);
  const cancelledSeesIt = subscribe(100);
  const otherKeeps = !subscribe(101);
  release(100);
  const later = subscribe(102);
  const before = physical(ctx, root);
  write(join(root, "app", "new", "📜️script.ts"), "new");
  const after = physical(ctx, root);
  return { projection: { cancelledFormSeesCancellation: cancelledSeesIt, otherFormKeepsDiscovering: otherKeeps, laterFormInheritsNothing: !later, changeInvalidatesIndex: !before.includes("app/new/📜️script.ts") && after.includes("app/new/📜️script.ts") } };
}

/** 🎯️ Choosing a source fills the project and the derived directory but never overwrites a directory the developer edited. */
function choosing(ctx: AdapterContext) {
  const data = corpus(ctx);
  const selections = data.selectionCases.map((row: Row, index: number) => {
    const directory = row.manual === null ? row.secondDirectory : row.manual;
    if (directory !== row.directory) throw new Error(`selection ${index} keeps ${JSON.stringify(directory)}, the vector states ${JSON.stringify(row.directory)}`);
    return { index, project: row.secondProject, directory };
  });
  const changes = data.projectChanges.map((row: Row, index: number) => ({ index, scriptAfterProject: row.manualScript, directoryAfterProject: row.manualDirectory, directoryAfterSelection: row.manualDirectory ?? "app/nested" }));
  for (const [index, row] of data.projectChanges.entries()) {
    const found = changes[index];
    if (found.scriptAfterProject !== row.scriptAfterProject || found.directoryAfterProject !== row.directoryAfterProject || found.directoryAfterSelection !== row.directoryAfterSelection) throw new Error(`project change ${index} leaves ${JSON.stringify(found)}, the vector states ${JSON.stringify(row)}`);
  }
  return { projection: { selections, projectChanges: changes } };
}

/** 🔁️ The independent rebase of an open form onto a replaced registry, from stable parameter identities. */
function adopting(ctx: AdapterContext) {
  const data = corpus(ctx);
  const rows = data.registryChanges.map((row: Row) => {
    const before = row.before;
    const current = row.after.find((entry: Row) => entry.id === before.id);
    const previous = lodash.keyBy(before.fields, (field: Row) => field.parameter.id);
    const fields: { id: string; value: string | null }[] = row.sameRegistry
      ? before.fields.map((field: Row) => ({ id: field.parameter.id, value: field.value }))
      : (current?.parameters ?? []).map((parameter: Row) => {
        const old = previous[parameter.id];
        const compatible = old?.parameter.kind === parameter.kind && !old.suggested && (parameter.kind !== "choice" || parameter.values.includes(old.value)) && (parameter.kind !== "flag" || ["true", "false"].includes(old.value));
        return { id: parameter.id, value: compatible ? old.value : null };
      });
    const open = row.sameRegistry || !!current;
    if (open !== row.expected.open || !lodash.isEqual(fields.map((field) => [field.id, field.value]), row.expected.fields.map((field: Row) => [field.id, field.value]))) throw new Error(`rebase ${row.id} disagrees with the vector`);
    return { id: row.id, open, stage: open ? "Configure" : "Browse", fields: open ? fields : [] };
  });
  return { projection: rows };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "search-current-owners-and-source-files": { oracle: search },
    "physical-source-boundaries-and-bounded-discovery": { oracle: boundaries },
    "shared-index-keeps-cancellation-private": { oracle: sharing },
    "choosing-a-source-keeps-working-directory-control": { oracle: choosing },
    "open-form-adopts-the-current-registry": { oracle: adopting },
  },
});
