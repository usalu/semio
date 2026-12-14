import ts from "typescript";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";

const root = process.cwd();
const patchPath = resolve(process.argv.find(arg => arg.startsWith("--patch="))?.slice(8) ?? join(import.meta.dir, "🗑️generated/typed-residency-1805/integration-v5.patch"));
const configPath = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/tsconfig.json");
const digest = (value: string) => createHash("sha256").update(value).digest("hex");
const normalize = (value: string) => resolve(value);
const checkedSource = (file: string) => readFileSync(file, "utf8");

function patchedFiles(patch: string, read: (path: string) => string | undefined): Map<string, string> {
  const rows = patch.split("\n"), result = new Map<string, string>();
  let at = 0;
  while (at < rows.length) {
    if (!rows[at]!.startsWith("diff --git ")) { at++; continue; }
    while (at < rows.length && !rows[at]!.startsWith("--- ")) at++;
    const oldName = rows[at++]?.slice(4), newName = rows[at++]?.slice(4);
    if (!oldName || !newName?.startsWith("b/")) throw new Error("Invalid patch headers");
    const path = normalize(join(root, newName.slice(2)));
    if (relative(root, path).startsWith(`..${sep}`)) throw new Error("Patch escapes workspace");
    const current = read(path), added = oldName === "/dev/null";
    if (added ? current !== undefined : current === undefined) throw new Error(`Unexpected preimage: ${path}`);
    const source = current === undefined ? [] : current.split("\n"), output: string[] = [];
    let cursor = 0;
    while (at < rows.length && !rows[at]!.startsWith("diff --git ")) {
      const header = /^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/u.exec(rows[at]!);
      if (!header) { at++; continue; }
      at++;
      const start = Math.max(0, Number(header[1]) - 1);
      if (start < cursor || start > source.length) throw new Error(`Invalid hunk position: ${path}`);
      output.push(...source.slice(cursor, start)); cursor = start;
      while (at < rows.length && /^[ +\-]/u.test(rows[at]!)) {
        const row = rows[at++]!, marker = row[0], text = row.slice(1);
        if (marker !== "+") { if (source[cursor] !== text) throw new Error(`Patch preimage mismatch: ${path}:${cursor + 1}`); cursor++; }
        if (marker !== "-") output.push(text);
      }
    }
    output.push(...source.slice(cursor));
    result.set(path, output.join("\n") + (added ? "\n" : ""));
  }
  return result;
}

function virtualHost(options: ts.CompilerOptions, overlay: ReadonlyMap<string, string>): ts.CompilerHost {
  const host = ts.createCompilerHost(options, true), read = host.readFile.bind(host), exists = host.fileExists.bind(host), directories = host.directoryExists?.bind(host), list = host.getDirectories?.bind(host), realpath = host.realpath?.bind(host);
  const virtualDirs = new Set<string>();
  for (const file of overlay.keys()) for (let dir = dirname(file); dir.startsWith(root) && !existsSync(dir); dir = dirname(dir)) virtualDirs.add(dir);
  host.readFile = file => overlay.get(normalize(file)) ?? read(file);
  host.fileExists = file => overlay.has(normalize(file)) || exists(file);
  host.directoryExists = dir => virtualDirs.has(normalize(dir)) || Boolean(directories?.(dir));
  host.getDirectories = dir => [...new Set([...(list?.(dir) ?? []), ...[...virtualDirs].filter(child => dirname(child) === normalize(dir))])];
  host.realpath = path => overlay.has(normalize(path)) || virtualDirs.has(normalize(path)) ? normalize(path) : realpath?.(path) ?? path;
  host.getSourceFile = (file, languageVersion, onError) => { const text = host.readFile(file); if (text === undefined) { onError?.(`Cannot read ${file}`); return undefined; } return ts.createSourceFile(file, text, languageVersion, true); };
  host.writeFile = () => { throw new Error("Unexpected compiler write"); };
  return host;
}

function diagnostics(program: ts.Program) {
  return ts.getPreEmitDiagnostics(program).map(d => ({ file: d.file ? relative(root, d.file.fileName) : null, start: d.start ?? null, code: d.code, category: ts.DiagnosticCategory[d.category], message: ts.flattenDiagnosticMessageText(d.messageText, "\n") }));
}


const patch = checkedSource(patchPath), patchHash = digest(patch), configHash = digest(checkedSource(configPath));
if (patch.includes("\\ No newline at end of file")) throw new Error("No-newline patch markers are unsupported");
const overlay = patchedFiles(patch, path => existsSync(path) ? checkedSource(path) : undefined);
const roots = [...overlay.keys()].filter(file => /\.tsx?$/u.test(file) && !file.endsWith(".d.ts"));
if (!roots.length) throw new Error("No TypeScript patch roots");
const preimages = new Map([...overlay.keys()].filter(existsSync).map(file => [file, digest(checkedSource(file))]));
const assertStable = () => { if (digest(checkedSource(patchPath)) !== patchHash || digest(checkedSource(configPath)) !== configHash || [...preimages].some(([file, hash]) => !existsSync(file) || digest(checkedSource(file)) !== hash) || [...overlay.keys()].some(file => !preimages.has(file) && existsSync(file))) throw new Error("Source, configuration or patch drifted; result is inconclusive"); };
if (process.argv.includes("--preflight")) { assertStable(); console.log(JSON.stringify({ patchHash, configHash, files: [...overlay.keys()].map(file => relative(root, file)), roots: roots.length })); process.exit(0); }
const config = ts.readConfigFile(configPath, ts.sys.readFile);
if (config.error) throw new Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
const wholeProject = process.argv.includes("--whole-project"), candidate = !process.argv.includes("--baseline");
const parsed = ts.parseJsonConfigFileContent(wholeProject ? config.config : { ...config.config, files: roots.filter(existsSync), include: [], exclude: [] }, ts.sys, dirname(configPath), { noEmit: true, incremental: false, tsBuildInfoFile: undefined }, configPath);
if (parsed.errors.length) throw new Error(ts.formatDiagnosticsWithColorAndContext(parsed.errors, { getCurrentDirectory: () => root, getCanonicalFileName: x => x, getNewLine: () => "\n" }));
assertStable();
const programRoots = candidate ? [...new Set([...parsed.fileNames, ...roots])] : parsed.fileNames;
const program = ts.createProgram(programRoots, parsed.options, virtualHost(parsed.options, candidate ? overlay : new Map()));
if (candidate) for (const file of roots) if (program.getSourceFile(file)?.text !== overlay.get(file)) throw new Error(`Candidate source was not used: ${file}`);
const found = diagnostics(program); assertStable();
console.log(JSON.stringify({ phase: candidate ? "candidate" : "baseline", patchHash, configHash, wholeProject, compilerVersion: ts.version, roots: roots.map(file => relative(root, file)), preimages: Object.fromEntries([...preimages].map(([file, hash]) => [relative(root, file), hash])), sourceFiles: program.getSourceFiles().length, diagnostics: found }, null, 2));
if (found.length) process.exitCode = 1;
