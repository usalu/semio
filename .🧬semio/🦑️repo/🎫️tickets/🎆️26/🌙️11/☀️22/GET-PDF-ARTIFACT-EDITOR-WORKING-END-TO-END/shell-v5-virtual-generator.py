"""🧪 Create a one-program virtual checker without changing the prior host."""
from pathlib import Path
ticket = Path(__file__).parent
source = (ticket / "shell-v4-virtual-typecheck.ts").read_text()
head = source[:source.index('if (process.argv.includes("--selftest"))')]
head = head.replace('const patchPath = join(import.meta.dir, "🗑️generated/regrow-diagnostic/integration-v4.patch");', 'const patchPath = resolve(process.argv.find(arg => arg.startsWith("--patch="))?.slice(8) ?? join(import.meta.dir, "🗑️generated/typed-residency-1805/integration-v5.patch"));')
head = head.replace('result.set(path, output.join("\\n"));', 'result.set(path, output.join("\\n") + (added ? "\\n" : ""));')
tail = r'''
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
'''
output = ticket / "shell-v5-virtual-check.ts"
if output.exists(): raise SystemExit("Refusing to overwrite an existing checker")
output.write_text(head + tail)
print(output)
