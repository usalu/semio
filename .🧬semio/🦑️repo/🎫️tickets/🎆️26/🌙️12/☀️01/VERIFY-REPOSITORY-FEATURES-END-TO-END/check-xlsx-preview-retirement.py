from pathlib import Path
import json, runpy, subprocess

staged = {}
write_text = Path.write_text
try:
    Path.write_text = lambda path, text, *args, **kwargs: staged.__setitem__(str(path), text)
    runpy.run_path(str(Path(__file__).with_name("apply-xlsx-preview-retirement.py")))
finally:
    Path.write_text = write_text
node = r"""
const Parser = require("web-tree-sitter");
(async () => {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  let input = "";
  for await (const chunk of process.stdin) input += chunk;
  for (const [path, source] of Object.entries(JSON.parse(input))) {
    const tree = parser.parse(source);
    if (tree.rootNode.hasError()) { console.error(`Syntax errors: ${path}`); process.exitCode = 1; }
    else console.log(`Syntax OK: ${path}`);
  }
})();
"""
result = subprocess.run(["repo", "tools", "exec", "--light", "node", "--", "-e", node], input=json.dumps(staged), text=True, check=False)
raise SystemExit(result.returncode)
