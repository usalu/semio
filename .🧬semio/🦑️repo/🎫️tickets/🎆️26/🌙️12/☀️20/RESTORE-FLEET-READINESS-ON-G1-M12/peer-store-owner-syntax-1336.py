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
import base64
oid="7b57f29fa761252922cc3b19f06306b8dc9590b7"
cmd=["repo","tools","exec","--light","gh","--","api",f"repos/usalu/semio/git/blobs/{oid}","--jq",".content"]
reply=subprocess.run(cmd,capture_output=True,check=True,timeout=12).stdout
if len(reply)>65536:
    raise ValueError("unexpected archived Store source response")
archived=base64.b64decode(b"".join(reply.split()),validate=True)
if hashlib.sha256(archived).hexdigest()!="b41a65a7d7afe04ee2da3ca0b9bf8525b2321e908eeb65f9410cc563967e2e6d" or hashlib.sha1(f"blob {len(archived)}\0".encode()+archived).hexdigest()!=oid:
    raise ValueError("archived source identity differs")
definition=definition.replace("native-worker-policy-refusal-1251.patch","peer-store-owner-1330.patch")
definition=definition.replace("ffb789fd3d5f30bc1ba878029605f72ce38d96e5410eeeadb15114722d5f5868","8d2c5a5f7cb05a67d9e17f8b4dd5139c12bb00c407f4a9576a86e3f36b6d0f9b")
lines=definition.splitlines(keepends=True)
for i,line in enumerate(lines):
    if line.startswith("targets="):
        lines[i]='targets=("🔌️store-gate/🦀️.rs",)\n'
    if line.startswith("assert len(rendered)==2"):
        lines[i]='assert len(rendered)==1\n'
definition="".join(lines).replace("raw=Path(name).read_bytes()","raw=archived")
namespace={"__file__":str(helper),"archived":archived}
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
