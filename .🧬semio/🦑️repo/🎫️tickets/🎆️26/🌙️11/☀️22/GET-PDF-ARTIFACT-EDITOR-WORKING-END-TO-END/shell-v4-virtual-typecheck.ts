import ts from "typescript";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";

const root = process.cwd();
const patchPath = join(import.meta.dir, "🗑️generated/regrow-diagnostic/integration-v4.patch");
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
    result.set(path, output.join("\n"));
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

if (process.argv.includes("--selftest")) {
  const file = join(root, "virtual-selftest/main.ts"), declaration = join(root, "virtual-selftest/new/lib.d.mts");
  const options: ts.CompilerOptions = { noLib: true, noEmit: true, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, strict: true };
  const overlay = new Map([[file, 'import { value } from "./new/lib.mjs";\nconst broken: string = value;\n'], [declaration, "export declare const value: number;\n"]]);
  const program = ts.createProgram([file], options, virtualHost(options, overlay)), found = diagnostics(program);
  if (!found.some(d => d.code === 2322) || found.some(d => d.code === 2307) || !program.getSourceFile(declaration)) throw new Error(`Virtual host self-test failed: ${JSON.stringify(found)}`);
  const missing = ts.createProgram([file], options, virtualHost(options, new Map([[file, overlay.get(file)!]])));
  if (!diagnostics(missing).some(d => d.code === 2307)) throw new Error("Missing import self-test failed");
  console.log("Virtual declaration resolution, type-error detection and missing-import refusal passed");
} else {
  const patch = checkedSource(patchPath), patchHash = digest(patch);
  const overlay = patchedFiles(patch, path => existsSync(path) ? checkedSource(path) : undefined);
  if (overlay.size !== 6) throw new Error(`Expected six patch files, got ${overlay.size}`);
  const roots = [...overlay.keys()].filter(file => /\.tsx?$/u.test(file) && !file.endsWith(".d.ts"));
  const declaration = [...overlay.keys()].find(file => file.endsWith(".d.mts"));
  if (roots.length !== 4 || !declaration) throw new Error("Expected four TS roots and one declaration");
  if (process.argv.includes("--preflight")) { console.log(JSON.stringify({ patchHash, files: [...overlay.keys()].map(file => relative(root, file)), roots: roots.length })); process.exit(0); }
  const preimages = new Map([...overlay.keys()].filter(existsSync).map(file => [file, digest(checkedSource(file))]));
  const assertStable = () => { if (digest(checkedSource(patchPath)) !== patchHash || [...preimages].some(([file, hash]) => !existsSync(file) || digest(checkedSource(file)) !== hash) || [...overlay.keys()].some(file => !preimages.has(file) && existsSync(file))) throw new Error("Source or patch drifted; result is inconclusive"); };
  const config = ts.readConfigFile(configPath, ts.sys.readFile);
  if (config.error) throw new Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
  const parsed = ts.parseJsonConfigFileContent({ ...config.config, files: roots, include: [], exclude: [] }, ts.sys, dirname(configPath), { noEmit: true, incremental: false, tsBuildInfoFile: undefined }, configPath);
  if (parsed.errors.length) throw new Error(ts.formatDiagnosticsWithColorAndContext(parsed.errors, { getCurrentDirectory: () => root, getCanonicalFileName: x => x, getNewLine: () => "\n" }));
  const run = (files: ReadonlyMap<string, string>, name: string) => {
    assertStable();
    const program = ts.createProgram(roots, parsed.options, virtualHost(parsed.options, files));
    if (name === "candidate") {
      for (const file of roots) if (program.getSourceFile(file)?.text !== overlay.get(file)) throw new Error(`Candidate root was not used: ${file}`);
      if (program.getSourceFile(declaration)?.text !== overlay.get(declaration)) throw new Error("Virtual declaration was not resolved");
    }
    const result = diagnostics(program); assertStable();
    return { name, files: program.getSourceFiles().length, diagnostics: result };
  };
  const baseline = run(new Map(), "baseline"), candidate = run(overlay, "candidate");
  const identity = (d: ReturnType<typeof diagnostics>[number]) => JSON.stringify([d.file, d.code, d.category, d.message]);
  const old = new Set(baseline.diagnostics.map(identity)), newDiagnostics = candidate.diagnostics.filter(d => !old.has(identity(d)));
  console.log(JSON.stringify({ patchHash, configPath: relative(root, configPath), roots: roots.map(file => relative(root, file)), preimages: Object.fromEntries([...preimages].map(([file, hash]) => [relative(root, file), hash])), baseline, candidate, newDiagnostics }, null, 2));
  if (candidate.diagnostics.length) process.exitCode = 1;
}
