const { spawnSync } = require("node:child_process");
const { readFileSync } = require("node:fs");
const path = require("node:path");
const ts = require("typescript");

const [configFile, start = "0", limit = "5470", count = "160"] = process.argv.slice(2);
const config = path.resolve(configFile);
const read = ts.readConfigFile(config, ts.sys.readFile);
if (read.error) throw new Error(ts.flattenDiagnosticMessageText(read.error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(read.config, ts.sys, path.dirname(config), { noEmit: true }, config);
if (parsed.errors.length) throw new Error(ts.formatDiagnosticsWithColorAndContext(parsed.errors, ts.createCompilerHost(parsed.options)));

const roots = parsed.fileNames.sort();
const index = Number(start);
const size = Number(count);
const end = Math.min(roots.length, index + Number(limit));
if (!Number.isSafeInteger(index) || index < 0 || !Number.isSafeInteger(size) || size <= 0 || end <= index) {
  throw new Error("Specify an existing root range and a positive shard size");
}

if (process.env.SEMIO_OS_SHARD_WORKER === "1") {
  const ambient = roots.filter(file => file.endsWith(".d.ts") || /\bdeclare\s+(?:global|module)\b/.test(readFileSync(file, "utf8")));
  const program = ts.createProgram([...new Set([...ambient, ...roots.slice(index, end)])], parsed.options);
  const diagnostics = [...program.getOptionsDiagnostics(), ...program.getGlobalDiagnostics()];
  for (const root of roots.slice(index, end)) {
    const source = program.getSourceFile(root);
    if (!source) throw new Error(`Missing source in program: ${root}`);
    diagnostics.push(...program.getSyntacticDiagnostics(source), ...program.getSemanticDiagnostics(source));
  }
  if (diagnostics.length) {
    process.stderr.write(ts.formatDiagnosticsWithColorAndContext(diagnostics, ts.createCompilerHost(parsed.options)));
    process.exitCode = 1;
  }
  console.log(`Checked roots ${index + 1}–${end} of ${roots.length} with ${diagnostics.length} diagnostics`);
} else {
  for (let from = index; from < end; from += size) {
    const length = Math.min(size, end - from);
    const worker = spawnSync(process.execPath, ["--max-old-space-size=1850", __filename, config, String(from), String(length)], {
      env: { ...process.env, SEMIO_OS_SHARD_WORKER: "1" }, stdio: "inherit",
    });
    if (worker.error) throw worker.error;
    if (worker.status !== 0) {
      console.error(`Roots ${from + 1}–${from + length} exited with ${worker.status ?? worker.signal}`);
      process.exitCode = 1;
    }
  }
}
