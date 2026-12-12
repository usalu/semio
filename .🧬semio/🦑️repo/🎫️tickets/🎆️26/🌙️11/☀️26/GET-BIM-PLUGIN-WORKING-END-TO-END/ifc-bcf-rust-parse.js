const Parser = require("web-tree-sitter");
const fs = require("fs");
const path = require("path");
const crypto = require("crypto");
const repo = "/Users/ueli/.local/share/semio/repo/g/041257a54b552c535ff4ad99c98b293f92044f934b98504f0267af57dd6f696c/repo";
const stage = path.join(import.meta.dir, process.argv[2] || "ifc-bcf-controlled-stage.py");
const code = `import runpy,contextlib,io,json,sys
with contextlib.redirect_stdout(io.StringIO()): d=runpy.run_path(sys.argv[1])
print(json.dumps({str(p):s for p,s in {**d["changes"],**(d.get("new") if isinstance(d.get("new"),dict) else {})}.items() if str(p).endswith(".rs")},ensure_ascii=False))`;
const result = Bun.spawnSync([repo, "tools", "exec", "--light", "python", "--", "-c", code, stage], {stdout:"pipe",stderr:"pipe"});
if (result.exitCode !== 0) throw new Error(result.stderr.toString());
const files = JSON.parse(result.stdout.toString());
const hashes = JSON.parse(fs.readFileSync(path.join(import.meta.dir, process.argv[3] || "🗑️generated/ifc-bcf-controlled-hashes.json"), "utf8"));
const sha = (s) => crypto.createHash("sha256").update(s).digest("hex");
await Parser.init();
const language = await Parser.Language.load(".cache/b/d/m/j/82816453106c24a5663a/node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm");
const parser = new Parser(); parser.setLanguage(language);
let failures = 0;
for (const [file, after] of Object.entries(files)) {
  const before = fs.existsSync(file) ? fs.readFileSync(file, "utf8") : "";
  if ((hashes[file].pre === null ? fs.existsSync(file) : sha(before) !== hashes[file].pre) || sha(after) !== hashes[file].post) throw new Error(`digest mismatch: ${file}`);
  const oldTree = parser.parse(before), newTree = parser.parse(after);
  function errors(node, out) {
    if (node.type === "ERROR" || node.isMissing()) out.push(`${node.type}@${node.startPosition.row+1}:${node.startPosition.column+1}`);
    for (const child of node.children) errors(child, out);
  }
  const oldErrors=[], newErrors=[]; errors(oldTree.rootNode,oldErrors); errors(newTree.rootNode,newErrors);
  if (oldErrors.length || newErrors.length) { failures++; console.log(file, "pre",oldErrors.join(","),"post",newErrors.join(",")); }
}
console.log(`Parsed ${Object.keys(files).length} staged Rust files; ${failures} files have parse errors`);
if (failures) process.exit(1);
