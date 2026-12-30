"""🌿 Parse the exact scratch Rust patch using a pinned test-only grammar."""
import hashlib,json,subprocess,sys,urllib.request
from pathlib import Path

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
grammar=generated/"rust-0.24.2.wasm"
digest="24c89bd9252255e4aebbcbd7d2d308bd92c86dd95a130fdc80efa49577b8d738"
if not grammar.exists():
    url="https://github.com/tree-sitter/tree-sitter-rust/releases/download/v0.24.2/tree-sitter-rust.wasm"
    with urllib.request.urlopen(url,timeout=12) as res:
        data=res.read(1118100)
    if len(data)!=1118099 or hashlib.sha256(data).hexdigest()!=digest:
        raise ValueError("grammar dist differs from its release asset")
    with grammar.open("xb") as file:
        file.write(data)
if hashlib.sha256(grammar.read_bytes()).hexdigest()!=digest:
    raise ValueError("grammar digest moved")
import base64,io,tarfile
runtime=generated/"rust-parser-runtime-02510"
integrity="Y09sF44/13XvgVKgO2cNDw5rGk6s26MgoZPXLESvMXeefBf7i6/73eFurre0IsTW6E14Y0ArIzhUMmjoc7xyzA=="
url="https://registry.npmjs.org/web-tree-sitter/-/web-tree-sitter-0.25.10.tgz"
with urllib.request.urlopen(url,timeout=12) as res:
    archive=res.read(2*1024**2+1)
if len(archive)>2*1024**2 or base64.b64encode(hashlib.sha512(archive).digest()).decode()!=integrity:
    raise ValueError("unexpected test parser tarball")
runtime.mkdir(exist_ok=True)
with tarfile.open(fileobj=io.BytesIO(archive),mode="r:gz") as pkg:
    for name in ("tree-sitter.cjs","tree-sitter.wasm"):
        member=pkg.getmember("package/"+name)
        if not member.isfile() or not 0<member.size<1024**2:
            raise ValueError("unexpected runtime package structure")
        expected=pkg.extractfile(member).read()
        path=runtime/name
        if not path.exists():
            with path.open("xb") as file:
                file.write(expected)
        if path.is_symlink() or path.read_bytes()!=expected:
            raise ValueError("test runtime changed")
helper=ticket/"native-worker-policy-rustfmt-check.py"
definition=helper.read_text().split("for name, data, digest, hunks in rendered:",1)[0]
targets=tuple(line[6:] for line in (generated/"native-worker-policy-refusal-1251.patch").read_text().splitlines() if line.startswith("--- a/") and line.endswith(".rs"))
if not targets or len(set(targets))!=len(targets):
    raise ValueError("unexpected set of modified Rust files")
lines=definition.splitlines(keepends=True)
for i,line in enumerate(lines):
    if line.startswith("targets="):
        lines[i]=f"targets={targets!r}\n"
    if line.startswith("assert len(rendered)==2"):
        lines[i]=f"assert len(rendered)=={len(targets)} and len({{r[0] for r in rendered}})=={len(targets)}\n"
definition="".join(lines)
namespace={"__file__":str(helper)}
exec(compile(definition,str(helper),"exec"),namespace)
payload=[{"path":name,"text":data.decode(),"sha256":hashlib.sha256(data).hexdigest()} for name,data,_,_ in namespace["rendered"]]
node=r'''
const old = require(process.argv[2]);
const fs = require("node:fs");
const assert = require("node:assert/strict");
const crypto = require("node:crypto");
const hash = bytes => crypto.createHash("sha256").update(bytes).digest("hex");
(async () => {
  const Parser = old.Parser || old;
  await Parser.init();
  const grammar = await (old.Language || Parser.Language).load(process.argv[1]);
  const parser = new Parser();
  parser.setLanguage(grammar);
  const hasError = node => typeof node.hasError === "function" ? node.hasError() : node.hasError;
  assert.equal(hasError(parser.parse("fn invalid( {").rootNode), true);
  assert.equal(hasError(parser.parse("fn valid() {}").rootNode), false);
  for (const file of JSON.parse(fs.readFileSync(0, "utf8"))) {
    assert.equal(hash(file.text), file.sha256);
    const tree = parser.parse(file.text);
    assert.equal(tree.rootNode.type, "source_file");
    assert.equal(hasError(tree.rootNode), false, file.path);
    console.log(JSON.stringify({path:file.path, syntax:"passed", sha256:file.sha256}));
    tree.delete();
  }
})().catch(error => { console.error(error.message); process.exitCode = 1; });
'''
run=subprocess.run(["repo","tools","exec","--light","node","--","-e",node,str(grammar),str((runtime/"tree-sitter.cjs").resolve())],input=json.dumps(payload).encode(),timeout=20)
raise SystemExit(run.returncode)
