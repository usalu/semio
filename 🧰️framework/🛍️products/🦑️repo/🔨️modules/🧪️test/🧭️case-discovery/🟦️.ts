/** 🧭️ Test case discovery
 *
 * Walks the repository for test cases, resolves the collection indexes of a path and finds the repository root.
 */

//#region 🔌️Adapters
import { type Implementation } from "@semio-tech/framework/test/adapter";
import { lstatSync, readdirSync } from "node:fs";
import { basename, dirname, join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { findWorkspaceRoot } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { implementationOfAdapterKey, isExcludedTestPath, testAdapterFilenames, testFeatureFilename, testTaxonomy, type TestTaxonomy } from "../🗂️taxonomy/🟦️.ts";
import { digest } from "../🔢️digests/🟦️.ts";
//#endregion 🔌️Adapters

//#region 🔍️Discovery
/** 🔍️ One discovered test case: its owner, slug, feature, adapters and fixtures. */
export type DiscoveredCase = Readonly<{
  owner: string;
  ownerName: string;
  case: string;
  caseDir: string;
  featurePath: string;
  adapters: Readonly<Partial<Record<Implementation, string>>>;
  sharedFixtureDir: string | null;
  projectName: string;
}>;

/** 🙈️ Dependency, build and tool-cache directory names no walk enters; `.cache` is the repository-local build and tool store (hundreds of thousands of directories, never authored source). */
export const SKIP_DIR_NAMES = new Set(["node_modules", ".git", ".cache", "target", "dist", "📤️dist", "build", "out", "storybook-static", ".venv", "__pycache__", "obj", "bin", "🗑️generated"]);

export function walkDirectories(root: string, onDir: (absDir: string, relDir: string) => "enter" | "skip"): void {
  const stack: string[] = [root];
  while (stack.length > 0) {
    const dir = stack.pop()!;
    let entries: string[];
    try {
      entries = readdirSync(dir);
    } catch {
      continue;
    }
    for (const name of entries) {
      const abs = join(dir, name);
      let st;
      try {
        st = lstatSync(abs);
      } catch {
        continue;
      }
      if (!st.isDirectory() || st.isSymbolicLink()) continue;
      if (SKIP_DIR_NAMES.has(name)) continue;
      if (onDir(abs, relative(root, abs).split(sep).join("/")) === "enter") stack.push(abs);
    }
  }
}

/** 🏷️ Resolves the build project shared by the authored cases of one owner. */
export function testOwnerProjectName(ownerRel: string): string {
  const slug = ownerRel
    .split("/")
    .map((segment) => segment.replace(/[^a-zA-Z0-9]+/g, "").toLowerCase())
    .filter(Boolean)
    .join("-");
  return `test-${slug || "root"}-${digest(ownerRel).slice(0, 6)}`;
}

/** 🏷️ Identifies a case within its owning test project. */
export function testProjectName(ownerRel: string, caseSlug: string): string {
  return `${testOwnerProjectName(ownerRel)}-${caseSlug}`;
}

function readCase(root: string, owner: string, name: string, vocabulary: TestTaxonomy): DiscoveredCase | undefined {
  if (name === vocabulary.testFixturesDirName) return;
  const collection = join(root,owner,vocabulary.testsDirName), directory = join(collection,name);
  const local = (path: string) => relative(root,path).split(sep).join("/");
  const feature = join(directory,testFeatureFilename(vocabulary));
  if (!lstatSync(directory,{throwIfNoEntry:false})?.isDirectory() || !lstatSync(feature,{throwIfNoEntry:false})?.isFile()) return;
  const adapters: Partial<Record<Implementation,string>> = {};
  for (const [key,filename] of Object.entries(testAdapterFilenames(vocabulary))) {
    const path = join(directory,filename), implementation = implementationOfAdapterKey(root,key);
    if (implementation && lstatSync(path,{throwIfNoEntry:false})?.isFile()) adapters[implementation] = local(path);
  }
  const fixtures = join(collection,vocabulary.testFixturesDirName);
  return {owner, ownerName:basename(join(root,owner)), case:name, caseDir:local(directory), featurePath:local(feature), adapters,
    sharedFixtureDir:lstatSync(fixtures,{throwIfNoEntry:false})?.isDirectory()?local(fixtures):null, projectName:testProjectName(owner,name)};
}

/** 🎯️ Reads one authored case with the same physical boundaries as whole-repository discovery. */
export function discoverExactTestCase(root: string, owner: string, name: string): DiscoveredCase | undefined {
  const segments = owner === "." ? [] : owner.split("/");
  if ([...segments,name].some(part=>!part || part==="." || part===".." || /[/:\\]/u.test(part))) return;
  const vocabulary = testTaxonomy(root), collection = [...segments,vocabulary.testsDirName].join("/");
  if (testCollectionIndexes(collection,vocabulary.testsDirName,vocabulary).length!==1 || segments.at(-1)===vocabulary.schemaScopeOwnerLevels.moduleMemberDirName || testFixtureCollectionIndex(collection,vocabulary)>=0) return;
  let path = root;
  for (const part of [...segments,vocabulary.testsDirName]) {
    path = join(path,part);
    if (SKIP_DIR_NAMES.has(part) || !lstatSync(path,{throwIfNoEntry:false})?.isDirectory() || isExcludedTestPath(root,relative(root,path))) return;
  }
  return readCase(root,owner,name,vocabulary);
}

/**
 * 📂️ Walks every non-excluded path for `**​/🧪️tests/<case>/component.feature`. The owner is the
 * directory that holds `🧪️tests`; a case found under `📦️packages/<lang>` is still returned so the
 * taxonomy policy can report it rather than silently dropping the evidence.
 */
export function discoverTestCases(repoRoot: string): DiscoveredCase[] {
  const taxonomy = testTaxonomy(repoRoot);
  const found: DiscoveredCase[] = [];
  walkDirectories(repoRoot, (abs, rel) => {
    if (isExcludedTestPath(repoRoot, rel) || testFixtureCollectionIndex(rel, taxonomy) >= 0) return "skip";
    if (testCollectionIndexes(rel, taxonomy.testsDirName, taxonomy).at(-1) !== rel.split("/").length - 1) return "enter";
    const ownerAbs = dirname(abs);
    const ownerRel = relative(repoRoot, ownerAbs).split(sep).join("/") || ".";
    for (const entry of readdirSync(abs)) {
      const discovered=readCase(repoRoot,ownerRel,entry,taxonomy);
      if(discovered) found.push(discovered);
    }
    return "skip";
  });
  return found.sort((a, b) => a.projectName.localeCompare(b.projectName));
}
//#endregion 🔍️Discovery

//#region 🧾️Contract
/** 🧱️ Names only actual collections below the declared module boundary. */
export function testCollectionIndexes(path: string, name: string, taxonomy: TestTaxonomy): number[] {
  const segments = path.replaceAll("\\", "/").split("/");
  return segments.flatMap((segment, index) => segment === name && segments[index - 1] !== taxonomy.schemaScopeOwnerLevels.moduleMemberDirName ? [index] : []);
}

/** 🧪️ Keeps source-shaped samples within their actual fixture collection. */
export function testFixtureCollectionIndex(path: string, taxonomy: TestTaxonomy): number {
  return testCollectionIndexes(path, taxonomy.testFixturesDirName, taxonomy)[0] ?? -1;
}
//#endregion 🧾️Contract

//#region 🧭️Root
/** 📁️ Repository root, resolved from this package's own location. */
export function repoRootFromHere(): string {
  return findWorkspaceRoot(dirname(fileURLToPath(import.meta.url)));
}
//#endregion 🧭️Root
