import {registeredToolExecutableV1} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { readFileSync, realpathSync } from "node:fs";
import { dirname, extname, join, relative } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import ts from "typescript";
import { getWorkspaceRoot } from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🟦️.ts";
import { repositoryVitestPolicyV1 } from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/📋️context/🔣️policy/🟦️.ts";

//#region 🧬️Contract
/** ✂️ The declared strip-only surface: config specifiers that mark a vite/vitest config, the package entries those configs
 * externalize (Node then loads them without a bundler), and the syntax vectors both oracles must judge alike. */
interface NodeNativeTypeScriptFixture {
  readonly schemaVersion: 1;
  readonly configImportSpecifiers: readonly string[];
  readonly nativeEntries: readonly string[];
  readonly vectors: readonly { readonly name: string; readonly source: string; readonly stripOnly: boolean }[];
}

const root = getWorkspaceRoot();
const fixture = JSON.parse(readFileSync(join(import.meta.dir, "../🧫️fixtures/✂️node-native-typescript/🔣️.json"), "utf8")) as NodeNativeTypeScriptFixture;

const MODULE_EXTENSIONS = new Set([".ts", ".tsx", ".mts", ".js", ".mjs"]);
const STRIP_ONLY_CODES = new Set([1294, 1484, 1485]);
//#endregion 🧬️Contract

//#region 🔍️Surface
/** 🔗️ The specifiers Node's strip-only loader executes: every import or re-export declaration that is not `type`-only
 * (Node keeps an import whose names are all types, unlike a bundler). */
function runtimeSpecifiers(file: string): string[] {
  const source = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, false, extname(file) === ".tsx" ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  return source.statements.flatMap((statement) => {
    if (ts.isImportDeclaration(statement) && !statement.importClause?.isTypeOnly) return [(statement.moduleSpecifier as ts.StringLiteral).text];
    if (ts.isExportDeclaration(statement) && !statement.isTypeOnly && statement.moduleSpecifier) return [(statement.moduleSpecifier as ts.StringLiteral).text];
    return [];
  }).filter((specifier) => !specifier.startsWith("node:") && !specifier.startsWith("bun:"));
}

const stagedCopies = new Map<string, string>([["/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧩️images/🟦️.ts","/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H196/p4/x/images.ts"],["/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🎯️product/🟦️.ts","/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H196/p4/x/product.ts"]]);
/** 📍️ Resolves one specifier the way the loader will, answering `null` for installed third-party packages. */
function repositoryTarget(specifier: string, from: string): string | null {
  const resolved = (() => { const found = realpathSync(Bun.resolveSync(specifier, dirname(from))); return stagedCopies.get(found) ?? found; })();
  return resolved.startsWith(root + "/") && !resolved.includes("/node_modules/") ? resolved : null;
}

/** 🌳️ The static runtime closure Node parses when it imports one entry, stopping at installed packages. */
function nativeClosure(entry: string): string[] {
  const closure = new Set<string>(), queue = [realpathSync(join(root, entry))];
  while (queue.length) {
    const file = queue.pop()!;
    if (closure.has(file) || !MODULE_EXTENSIONS.has(extname(file))) continue;
    closure.add(file);
    for (const specifier of runtimeSpecifiers(file)) {
      const target = repositoryTarget(specifier, file);
      if (target !== null) queue.push(target);
    }
  }
  return [...closure].sort();
}

/** 🧾️ TypeScript's own verdict under `erasableSyntaxOnly` + `verbatimModuleSyntax`: every construct Node cannot strip, and
 * every value import of a type-only binding (which Node would keep and fail to link). */
function stripOnlyFindings(files: readonly string[], host?: ts.CompilerHost): string[] {
  const program = ts.createProgram(files, { noEmit: true, erasableSyntaxOnly: true, verbatimModuleSyntax: true, noResolve: true, noLib: true, types: [], target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, allowImportingTsExtensions: true, resolveJsonModule: true, jsx: ts.JsxEmit.ReactJSX, skipLibCheck: true }, host);
  return files.flatMap((file) => {
    const source = program.getSourceFile(file);
    if (source === undefined) return [];
    return [...program.getSyntacticDiagnostics(source), ...program.getSemanticDiagnostics(source)].filter((diagnostic) => STRIP_ONLY_CODES.has(diagnostic.code)).map((diagnostic) => {
      const { line } = source.getLineAndCharacterOfPosition(diagnostic.start ?? 0);
      return `${relative(root, file).replaceAll("\\", "/")}:${line + 1} TS${diagnostic.code}`;
    });
  });
}

/** 🟢️ Node's own answer for one source: its type stripper accepts it or refuses it. */
function nodeStripVerdicts(sources: readonly string[]): boolean[] {
  const script = 'import { stripTypeScriptTypes } from "node:module"; import { readFileSync } from "node:fs"; const sources = JSON.parse(readFileSync(0, "utf8")); process.stdout.write(JSON.stringify(sources.map((source) => { try { stripTypeScriptTypes(source); return true; } catch { return false; } })));';
  const run = spawnSync(registeredToolExecutableV1("node"), ["--no-warnings", "--input-type=module", "-e", script], { input: JSON.stringify(sources), encoding: "utf8" });
  expect(run.status, run.stderr).toBe(0);
  return JSON.parse(run.stdout) as boolean[];
}
//#endregion 🔍️Surface

//#region 🧪️Laws
test("strip-only vectors: TypeScript's erasableSyntaxOnly and Node's type stripper judge every vector alike", () => {
  
  expect(fixture["schemaVersion"]).toEqual(1);
  
  const node = nodeStripVerdicts(fixture.vectors.map((vector) => vector.source));
  const files = new Map(fixture.vectors.map((vector) => [join(root, `✂️${vector.name}.ts`), vector.source]));
  const host = ts.createCompilerHost({});
  const readFile = host.readFile.bind(host), fileExists = host.fileExists.bind(host), getSourceFile = host.getSourceFile.bind(host);
  host.readFile = (path) => files.get(path) ?? readFile(path);
  host.fileExists = (path) => files.has(path) || fileExists(path);
  host.getSourceFile = (path, language) => files.has(path) ? ts.createSourceFile(path, files.get(path)!, language, true, ts.ScriptKind.TS) : getSourceFile(path, language);
  const findings = stripOnlyFindings([...files.keys()], host);
  fixture.vectors.forEach((vector, index) => {
    expect(node[index], `node: ${vector.name}`).toBe(vector.stripOnly);
    expect(findings.some((finding) => finding.startsWith(`✂️${vector.name}.ts:`)), `typescript: ${vector.name}`).toBe(!vector.stripOnly);
  });
});

test("every native entry's runtime closure is erasable, imports types as types, and loads in Node without a bundler", () => {
  const closures = new Map(fixture.nativeEntries.map((entry) => [entry, nativeClosure(entry)] as const));
  const findings = stripOnlyFindings([...new Set([...closures.values()].flat())]);
  const reached = (finding: string): string => fixture.nativeEntries.filter((entry) => closures.get(entry)!.some((file) => finding.startsWith(`${relative(root, file).replaceAll("\\", "/")}:`))).join(", ");
  const problems = [...new Set(findings)].map((finding) => `${finding} (reached from ${reached(finding)})`);
  for (const entry of fixture.nativeEntries) {
    if (entry.includes("/🧪️testing/🎚️config/")) continue;
    const load = spawnSync(registeredToolExecutableV1("node"), ["--no-warnings", "--experimental-strip-types", "--input-type=module", "-e", `await import(${JSON.stringify(pathToFileURL(join(root, entry)).href)});`], { cwd: root, encoding: "utf8", env: { ...process.env, SEMIO_VITEST_POLICY: JSON.stringify(repositoryVitestPolicyV1(root)) } });
    if (load.status !== 0) problems.push(`${entry} does not load in Node: ${load.stderr.slice(0, 2048)}`);
  }
  expect(problems).toEqual([]);
}, 240_000);
//#endregion 🧪️Laws

// proof build 1795913814.296735: a result is never reused for another build of the siblings this file reads
