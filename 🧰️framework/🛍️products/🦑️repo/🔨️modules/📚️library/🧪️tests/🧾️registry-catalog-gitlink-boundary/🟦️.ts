import { expect, test } from "bun:test";
import { closeSync, mkdtempSync, openSync, readFileSync, readSync, rmSync, writeSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { transformSync } from "esbuild";
import picomatch from "picomatch";
import ts from "typescript";
import { isDiscoverySkipDirectory } from "../../🔍️discovery/🪧️owner-markers/🟦️.ts";

const repoRoot = resolve(import.meta.dir, "../../../../../../..");
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const vector = JSON.parse(readFileSync(join(import.meta.dir, "../🧫️fixtures/🧾️registry-catalog-gitlink-boundary/🔣️.json"), "utf8")) as {
  schemaVersion: number;
  virtualRoot: string;
  boundary: string;
  ancestorFile: string;
  siblingFile: string;
  nestedFiles: string[];
  ownerIndex: { packagesDirName: string; rows: string[]; known: string[]; candidates: string[] };
  execution: { target: string; command: string; cache: boolean };
};
const discoveryOwners = ["📇️registry-catalog-inputs", "🔐️taxonomy-authority", "🪧️owner-markers"].map((owner) => ts.createSourceFile(owner, readFileSync(join(repoRoot, library, "🔍️discovery", owner, "🟦️.ts"), "utf8"), ts.ScriptTarget.Latest, true));
const declaration = (name: string): ts.FunctionDeclaration => {
  const rows = discoveryOwners.flatMap((owner) => owner.statements.filter((node): node is ts.FunctionDeclaration => ts.isFunctionDeclaration(node) && node.name?.text === name));
  if (rows.length !== 1) throw new Error(`Expected exactly one ${name} implementation`);
  return rows[0]!;
};
const compilers = (code: string): string[] => [new Bun.Transpiler({ loader: "ts" }).transformSync(code), transformSync(code, { loader: "ts", target: "es2022" }).code];

/** 🧫️ In-memory tree with plain content/directory maps, tracking every read so nothing beneath a declared boundary can slip through unnoticed. */
function virtualFilesystem(root: string, files: Record<string, string>) {
  const content = new Map(Object.entries(files));
  const directories = new Set([""]);
  for (const path of content.keys()) for (let parent = dirname(path).replaceAll("\\", "/"); parent !== "."; parent = dirname(parent).replaceAll("\\", "/")) directories.add(parent);
  const reads: string[] = [], fileReads: string[] = [];
  const locate = (path: string): string => { const local = relative(root, path).replaceAll("\\", "/"); reads.push(local); return local; };
  const kind = (path: string) => ({ isDirectory: () => directories.has(path), isFile: () => content.has(path), isSymbolicLink: () => false, isBlockDevice: () => false, isCharacterDevice: () => false, isFIFO: () => false, isSocket: () => false });
  const inspect = (path: string) => { const local = locate(path); if (!content.has(local) && !directories.has(local)) throw new Error(`Unknown virtual node: ${local}`); return kind(local); };
  const api = {
    readdirSync(path: string) {
      const local = locate(path);
      if (!directories.has(local)) throw new Error(`Unknown virtual directory: ${local}`);
      return [...new Set([...directories, ...content.keys()])].filter((child) => child !== local && dirname(child).replaceAll("\\", "/").replace(/^\.$/u, "") === local).map((child) => child.split("/").at(-1)!).sort();
    },
    readFileSync(path: string) { const local = locate(path); fileReads.push(local); if (!content.has(local)) throw new Error(`Unknown virtual file: ${local}`); return content.get(local)!; },
    statSync: inspect,
    lstatSync: inspect,
  };
  return { api, reads, fileReads };
}

test("registry catalog gitlink boundaries parses only stage-zero 160000 index rows, NFC-normalized and cached", () => {
  const code = ["gitlinkRowsV1", "registryCatalogGitlinkBoundaries"].map((name) => declaration(name).getText().replace(/^export /u, "")).join("\n");
  const decomposedPath = "\u267b\ufe0fmit-bestand/re\u0301sistance";
  const rows = [
    "100644 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 0\t🔣️top-level.json",
    `160000 92036c7ca0149b43ddea28db8c8e516f983fe718 0\t${vector.boundary}`,
    "160000 92036c7ca0149b43ddea28db8c8e516f983fe718 1\t♻️mit-bestand/conflicted-stage",
    "100644 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb 0\t♻️mit-bestand/🔣️owner.json",
    `160000 cccccccccccccccccccccccccccccccccccccccc 0\t${decomposedPath}`,
  ].join("\0") + "\0";
  for (const compiled of compilers(code)) {
    const calls: { command: string; args: string[]; cwd?: string }[] = [];
    const execFileSyncStub = (command: string, args: string[], options: { cwd?: string; stdio: [string, number, string] }) => { calls.push({ command, args, cwd: options.cwd }); writeSync(options.stdio[1], rows); return { stdout: "" }; };
    const cache = new Map<string, ReadonlySet<string>>();
    const implementation = new Function("runToolSyncV1", "gitlinkBoundaryCache", "openSync", "closeSync", "readSync", "mkdtempSync", "rmSync", "tmpdir", "join", `${compiled}\nreturn registryCatalogGitlinkBoundaries;`)(execFileSyncStub, cache, openSync, closeSync, readSync, mkdtempSync, rmSync, tmpdir, join);
    const boundaries = implementation(repoRoot);
    expect([...boundaries].sort()).toEqual([vector.boundary, decomposedPath.normalize("NFC")].sort());
    expect(decomposedPath.normalize("NFC")).not.toBe(decomposedPath);
    expect(boundaries.has(decomposedPath)).toBe(false);
    expect(calls).toEqual([{ command: "git", args: ["-c", "core.fsmonitor=false", "ls-files", "--stage", "-z"], cwd: repoRoot }]);
    expect(implementation(repoRoot)).toBe(boundaries);
    expect(calls).toHaveLength(1);
  }
});

test("registry catalog gitlink boundaries scans a listing larger than one chunk without holding it, finding rows that straddle chunk edges", () => {
  const code = ["gitlinkRowsV1", "registryCatalogGitlinkBoundaries"].map((name) => declaration(name).getText().replace(/^export /u, "")).join("\n");
  const filler = (count: number, from: number) => Array.from({ length: count }, (_, index) => `100644 ${"a".repeat(40)} 0\t♻️filler/${"🧬".repeat(8)}/file-${from + index}.rs`);
  const gitlinks = Array.from({ length: 40 }, (_, index) => `160000 ${"c".repeat(40)} 0\tnested/repository-${index}`);
  const rows = gitlinks.flatMap((row, index) => [...filler(1500, index * 1500), row]);
  const listing = rows.join("\0") + "\0";
  expect(Buffer.byteLength(listing)).toBeGreaterThan(3 * (1 << 20));
  for (const compiled of compilers(code)) {
    const stub = (_command: string, _args: string[], options: { stdio: [string, number, string] }) => { writeSync(options.stdio[1], listing); return { stdout: "" }; };
    const implementation = new Function("runToolSyncV1", "gitlinkBoundaryCache", "openSync", "closeSync", "readSync", "mkdtempSync", "rmSync", "tmpdir", "join", `${compiled}\nreturn registryCatalogGitlinkBoundaries;`)(stub, new Map(), openSync, closeSync, readSync, mkdtempSync, rmSync, tmpdir, join);
    expect([...implementation(repoRoot)].sort()).toEqual(Array.from({ length: 40 }, (_, index) => `nested/repository-${index}`).sort());
  }
});

test("registry catalog owner index keeps every owner ancestor and prunes tracked directories without an owner beneath them", () => {
  const code = declaration("registryCatalogOwnerIndex").getText().replace(/^export /u, "");
  const { packagesDirName, rows, known, candidates } = vector.ownerIndex;
  const listing = rows.join("\0") + "\0";
  const oracleOwners = new Set<string>(), oracleKnown = new Set<string>([""]);
  const isPackageFile = picomatch(`**/${packagesDirName}/**`, { dot: true }), isRootPackageFile = picomatch(`${packagesDirName}/**`, { dot: true });
  for (const row of rows.map((value) => value.normalize("NFC")).filter((value) => !value.startsWith("."))) {
    for (let parent = dirname(row).replaceAll("\\", "/"); parent !== "."; parent = dirname(parent).replaceAll("\\", "/")) oracleKnown.add(parent);
    if (!isPackageFile(row) && !isRootPackageFile(row)) continue;
    const segments = row.split("/"), owner = segments.slice(0, segments.indexOf(packagesDirName)).join("/");
    for (let parent = owner; ; parent = dirname(parent).replaceAll("\\", "/")) { oracleOwners.add(parent === "." ? "" : parent); if (parent === "" || parent === ".") break; }
  }
  expect([...oracleOwners].sort()).toEqual([...candidates].sort());
  expect([...oracleKnown].sort()).toEqual([...known].sort());
  for (const compiled of compilers(code)) {
    const calls: { command: string; args: string[]; cwd?: string }[] = [];
    const execFileSyncStub = (command: string, args: string[], options: { cwd?: string }) => { calls.push({ command, args, cwd: options.cwd }); return { stdout: listing }; };
    const index = new Function("runToolSyncV1", `${compiled}\nreturn registryCatalogOwnerIndex;`)(execFileSyncStub)(repoRoot, packagesDirName);
    expect([...index.known].sort()).toEqual([...known].sort());
    expect([...index.candidates].sort()).toEqual([...candidates].sort());
    expect(calls).toEqual([{ command: "git", args: ["-c", "core.fsmonitor=false", "ls-files", "-z", "--cached"], cwd: repoRoot }]);
    const unavailable = new Function("runToolSyncV1", `${compiled}\nreturn registryCatalogOwnerIndex;`)(() => { throw new Error("no git"); })(repoRoot, packagesDirName);
    expect(unavailable).toBeUndefined();
  }
});

test("registry catalog input view treats a gitlink boundary as a terminal leaf", () => {
  const code = ["retryOnEintr", "readdirVanishing", "registryCatalogInputView"].map(name => declaration(name).getText().replace(/^export /u, "")).join("\n");
  const root = join(repoRoot, vector.virtualRoot);
  const files: Record<string, string> = { [vector.ancestorFile]: "{}", [vector.siblingFile]: "{}" };
  for (const path of vector.nestedFiles) files[path] = "{}";
  for (const compiled of compilers(code)) {
    const fs = virtualFilesystem(root, files);
    const factory = new Function("lstatSync", "readdirSync", "readFileSync", "resolve", "relative", "dirname", "join", "pathIsExcluded", "registryCatalogGitlinkBoundaries", "isDiscoverySkipDirectory", `${compiled}\nreturn registryCatalogInputView;`)(fs.api.lstatSync, fs.api.readdirSync, fs.api.readFileSync, resolve, relative, dirname, join, () => false, () => new Set([vector.boundary]), isDiscoverySkipDirectory);
    const view = factory(root, {});
    expect(view.kind(vector.boundary)).toBe("directory");
    expect(view.entries(vector.boundary)).toEqual([]);
    const visited: string[] = [];
    const walk = (path: string): void => {
      for (const entry of view.entries(path)) {
        const child = path ? `${path}/${entry.name}` : entry.name;
        visited.push(child);
        if (entry.nodeKind === "directory") walk(child);
      }
    };
    walk("");
    expect(visited).toContain(vector.boundary);
    expect(visited).toContain(vector.ancestorFile);
    expect(visited).toContain(vector.siblingFile);
    for (const nested of vector.nestedFiles) {
      expect(visited).not.toContain(nested);
      expect(fs.reads).not.toContain(nested);
      expect(fs.fileReads).not.toContain(nested);
    }
    expect(fs.reads.some((path) => path.startsWith(`${vector.boundary}/`))).toBe(false);
  }
});

test("registers the registry catalog gitlink boundary gate through Nx as an owner route that is never replayed from cache", () => {
  const expected = vector.execution;
  const project = JSON.parse(readFileSync(join(repoRoot, library, "📦️packages/🟦️typescript/📋️project.json"), "utf8"));
  expect(project.targets[expected.target]?.options.command).toBe(expected.command);
  expect(project.targets[expected.target]?.cache).toBe(expected.cache);
});
