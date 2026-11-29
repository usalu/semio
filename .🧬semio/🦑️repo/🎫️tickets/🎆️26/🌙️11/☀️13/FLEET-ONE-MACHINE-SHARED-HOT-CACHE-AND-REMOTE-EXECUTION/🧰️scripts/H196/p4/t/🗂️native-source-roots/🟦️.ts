import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, extname, join, relative } from "node:path";
import ts from "typescript";
import { getWorkspaceRoot } from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🟦️.ts";

//#region 🧬️Contract
/** 🗂️ The declared source roots of the repository and the configs below them: the specifiers that mark a vite/vitest config, the roots that may hold one, the directories no walk enters (installed packages, caches, build output) and the package entries the configs externalize, which Node then loads strip-only. */
interface SourceRootsFixtureV1 {
  readonly configImportSpecifiers: readonly string[];
  readonly sourceRoots: readonly string[];
  readonly skippedDirectories: readonly string[];
  readonly nativeEntries: readonly string[];
}

/** 🌲️ One tree to judge: its root and the declaration the walk obeys. */
interface SourceTreeV1 extends Omit<SourceRootsFixtureV1, "nativeEntries"> {
  readonly root: string;
}

const fixture = JSON.parse(readFileSync(join(import.meta.dir, "../🧫️fixtures/✂️node-native-typescript/🔣️.json"), "utf8")) as SourceRootsFixtureV1;
const checkout: SourceTreeV1 = { ...fixture, root: getWorkspaceRoot() };
const MODULE_EXTENSIONS = new Set([".ts", ".tsx", ".mts", ".js", ".mjs"]);

/** 🚫️ A declared source root that the tree does not hold: the declaration and the tree disagree, which is a failure of its own and never an empty walk. */
class DeclaredSourceRootAbsentV1 extends Error {
  readonly sourceRoot: string;
  constructor(sourceRoot: string) {
    super(`Declared source root absent: ${sourceRoot} / Deklarierte Quellwurzel fehlt: ${sourceRoot}`);
    this.name = "DeclaredSourceRootAbsent";
    this.sourceRoot = sourceRoot;
  }
}
//#endregion 🧬️Contract

//#region 🔍️Walk
/** 🗂️ The TypeScript files below one directory found by walking (a worker replica and a land overlay have no git index): the directories the declaration names are not entered. */
function typeScriptBelow(tree: SourceTreeV1, directory: string, found: string[] = []): string[] {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) { if (!tree.skippedDirectories.includes(entry.name)) typeScriptBelow(tree, join(directory, entry.name), found); }
    else if (entry.isFile() && /\.m?ts$/u.test(entry.name)) found.push(relative(tree.root, join(directory, entry.name)).replaceAll("\\", "/"));
  }
  return found;
}

/** 🔎️ Whether a file of the tree is a vite/vitest config: it imports one of the declared config specifiers. */
function isConfig(tree: SourceTreeV1, path: string): boolean {
  const markers = tree.configImportSpecifiers.map((specifier) => `from "${specifier}"`);
  try { const text = readFileSync(join(tree.root, path), "utf8"); return markers.some((marker) => text.includes(marker)); } catch { return false; }
}

/** ⚙️ The vite/vitest configs below exactly the declared source roots, sorted; a declared root the tree does not hold is a typed failure, a root that is not declared is never entered. */
function walkedConfigs(tree: SourceTreeV1): string[] {
  return tree.sourceRoots.flatMap((sourceRoot) => {
    const directory = join(tree.root, sourceRoot);
    let held = false;
    try { held = statSync(directory).isDirectory(); } catch { held = false; }
    if (!held) throw new DeclaredSourceRootAbsentV1(sourceRoot);
    return typeScriptBelow(tree, directory);
  }).filter((path) => isConfig(tree, path)).sort();
}

/** 🔗️ The specifiers Node's strip-only loader executes: every import or re-export declaration that is not `type`-only. */
function runtimeSpecifiers(file: string): string[] {
  const source = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, false, extname(file) === ".tsx" ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  return source.statements.flatMap((statement) => {
    if (ts.isImportDeclaration(statement) && !statement.importClause?.isTypeOnly) return [(statement.moduleSpecifier as ts.StringLiteral).text];
    if (ts.isExportDeclaration(statement) && !statement.isTypeOnly && statement.moduleSpecifier) return [(statement.moduleSpecifier as ts.StringLiteral).text];
    return [];
  }).filter((specifier) => !specifier.startsWith("node:") && !specifier.startsWith("bun:"));
}

/** 📍️ Resolves one specifier the way the loader will, answering `null` for installed third-party packages. */
function repositoryTarget(tree: SourceTreeV1, specifier: string, from: string): string | null {
  const resolved = realpathSync(Bun.resolveSync(specifier, dirname(from)));
  return resolved.startsWith(tree.root + "/") && !resolved.includes("/node_modules/") ? resolved : null;
}

/** 📦️ Workspace package entries the configs of a tree externalize: the config bundler inlines its relative graph and leaves every bare specifier to Node, so each one that resolves inside the tree is loaded strip-only. */
function configExternalizedEntries(tree: SourceTreeV1): string[] {
  const entries = new Set<string>();
  for (const config of walkedConfigs(tree)) {
    const bundled = new Set<string>(), queue = [realpathSync(join(tree.root, config))];
    while (queue.length) {
      const file = queue.pop()!;
      if (bundled.has(file) || !MODULE_EXTENSIONS.has(extname(file))) continue;
      bundled.add(file);
      for (const specifier of runtimeSpecifiers(file)) {
        const target = repositoryTarget(tree, specifier, file);
        if (target === null) continue;
        if (specifier.startsWith(".") || specifier.startsWith("/")) queue.push(target);
        else entries.add(relative(tree.root, target).replaceAll("\\", "/"));
      }
    }
  }
  return [...entries].sort();
}
//#endregion 🔍️Walk

//#region 🧪️Laws
test("a declared source root the tree does not hold fails by name, a root that is not declared is never entered, and the skipped directories are not walked", () => {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "native-roots-")));
  try {
    const config = 'import { defineConfig } from "vite";\nexport default defineConfig({});\n';
    for (const [path, text] of [["declared/a/vite.config.ts", config], ["declared/a/plain.ts", "export const x = 1;\n"], ["declared/node_modules/p/vite.config.ts", config], ["undeclared/vite.config.ts", config], ["declared/file-root", ""]] as const) {
      mkdirSync(dirname(join(root, path)), { recursive: true });
      writeFileSync(join(root, path), text);
    }
    const tree: SourceTreeV1 = { root, configImportSpecifiers: ["vite", "vitest/config"], sourceRoots: ["declared"], skippedDirectories: ["node_modules"] };
    expect(walkedConfigs(tree)).toEqual(["declared/a/vite.config.ts"]);
    expect(walkedConfigs({ ...tree, sourceRoots: ["undeclared", "declared"] })).toEqual(["declared/a/vite.config.ts", "undeclared/vite.config.ts"]);
    for (const missing of ["absent", "declared/file-root"]) {
      const failure = (() => { try { walkedConfigs({ ...tree, sourceRoots: ["declared", missing] }); } catch (error) { return error; } return undefined; })();
      expect(failure).toBeInstanceOf(DeclaredSourceRootAbsentV1);
      expect((failure as DeclaredSourceRootAbsentV1).sourceRoot).toBe(missing);
      expect((failure as Error).message).toContain(`Declared source root absent: ${missing}`);
      expect((failure as Error).message).toContain(`Deklarierte Quellwurzel fehlt: ${missing}`);
    }
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("the packages vite/vitest configs externalize are exactly the declared native surface", () => {
  expect(configExternalizedEntries(checkout)).toEqual([...fixture.nativeEntries].sort());
}, 60_000);

test("the declared source roots hold every config the git index tracks (git is the independent oracle where an index exists) and no ticket folder is walked", () => {
  const walked = walkedConfigs(checkout);
  expect(walked.length).toBeGreaterThan(0);
  expect(walked.filter((path) => path.startsWith(".\u{1F9EC}"))).toEqual([]);
  const listed = spawnSync("git", ["ls-files", "-z", "--", "*.ts", "*.mts"], { cwd: checkout.root, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 });
  if (listed.status !== 0) return;
  const tracked = listed.stdout.split("\0").filter((path) => path && !path.startsWith(".\u{1F9EC}semio/") && isConfig(checkout, path));
  expect(tracked.filter((path) => !walked.includes(path))).toEqual([]);
});
//#endregion 🧪️Laws

// proof build 1795913814.297097: a result is never reused for another build of the siblings this file reads
