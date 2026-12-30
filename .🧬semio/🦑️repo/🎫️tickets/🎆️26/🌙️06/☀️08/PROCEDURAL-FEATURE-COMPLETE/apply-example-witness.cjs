const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const crypto = require("node:crypto");
const { createRequire } = require("node:module");
const ts = require("typescript");
const Parser = require("web-tree-sitter");
const scripts = ["example-witness-writer.cjs", "example-witness-wgpu.cjs", "browser-witness-integration.cjs", "stage-publication-sink.cjs"];
const root = process.cwd();
const outputs = new Map();
const baselines = new Map();
const checksum = (bytes) => crypto.createHash("sha256").update(bytes).digest("hex");
const current = (file) => fs.existsSync(file) ? checksum(fs.readFileSync(file)) : null;

function collect(script) {
  const file = path.join(__dirname, script);
  const localRequire = createRequire(file);
  const intercepted = {
    readFileSync: fs.readFileSync,
    existsSync: fs.existsSync,
    mkdirSync() {},
    writeFileSync(target, text, options) {
      const absolute = path.resolve(target);
      const relative = path.relative(root, absolute);
      assert(relative && !relative.startsWith("..") && !path.isAbsolute(relative), "target outside workspace: " + absolute);
      assert([...absolute].length <= 256, "target path exceeds 256 characters: " + absolute);
      const bytes = Buffer.isBuffer(text) ? text : Buffer.from(text, typeof options === "string" ? options : options?.encoding);
      assert(!outputs.has(absolute), "more than one script owns " + relative);
      baselines.set(absolute, current(absolute));
      outputs.set(absolute, bytes);
    },
  };
  const requireSource = (name) => name === "fs" || name === "node:fs" ? intercepted : localRequire(name);
  requireSource.resolve = localRequire.resolve;
  const execute = new Function("require", "process", "console", "__dirname", "__filename", fs.readFileSync(file, "utf8"));
  execute(requireSource, { argv: [process.execPath, file, "--apply"] }, { log() {} }, __dirname, file);
}

async function main() {
  for (const script of scripts) collect(script);
  assert(outputs.size > 0, "source batch is empty");
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  let rust = 0;
  let typescript = 0;
  for (const [file, bytes] of outputs) {
    if (file.endsWith(".rs")) {
      const tree = parser.parse(bytes.toString("utf8"));
      assert(!tree.rootNode.hasError(), "Rust syntax error in " + file);
      tree.delete();
      rust++;
    } else if (/\.tsx?$/u.test(file)) {
      const result = ts.transpileModule(bytes.toString("utf8"), {
        compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ESNext, jsx: ts.JsxEmit.Preserve },
        reportDiagnostics: true, fileName: file,
      });
      const errors = (result.diagnostics ?? []).filter((row) => row.category === ts.DiagnosticCategory.Error);
      assert(!errors.length, file + ": " + errors.map((row) => ts.flattenDiagnosticMessageText(row.messageText, "\n")).join("\n"));
      typescript++;
    }
  }
  parser.delete();
  for (const [file, expected] of baselines) assert.equal(current(file), expected, "source changed during validation: " + file);
  const apply = process.argv.includes("--apply");
  if (apply) {
    for (const [file, bytes] of outputs) {
      fs.mkdirSync(path.dirname(file), { recursive: true });
      fs.writeFileSync(file, bytes);
    }
    for (const [file, bytes] of outputs) assert.equal(current(file), checksum(bytes), "applied bytes differ: " + file);
  }
  console.log(JSON.stringify({ applied: apply, files: outputs.size, rust, typescript, paths: [...outputs.keys()].map((file) => path.relative(root, file)) }));
}

main().catch((error) => { console.error(error); process.exitCode = 1; });
