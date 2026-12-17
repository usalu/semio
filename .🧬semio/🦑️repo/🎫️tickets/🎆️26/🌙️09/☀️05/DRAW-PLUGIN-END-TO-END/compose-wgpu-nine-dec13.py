"""🧩 Compose the nine hash-guarded WGPU stages into a ticket-local candidate."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import collections, difflib, json, subprocess

P = Path(__file__).resolve().parent
G = P / "🗑️generated"
items = [
("wgpu-group-renderer-composed-dec13","d5666dd4fdce97582065c156b3aac720be7c9994c3d737c3e85915d3cbd38d54"),
("wgpu-retained-primitive-backing-dec13","01210675cfb052b74063a8f9a1b95c65ade6d9632e06c6e025c670d0b87a2ab2"),
("wgpu-retained-scene-frame-dec13","484ec618b1e560f6e57b997ca442242ced32679d99833ac85922bda228a92488"),
("wgpu-present-commit-authority-dec13","e77027d88f3d3bd178d289e6734e7ea7279bd103b115c3c4074a6574544f1e72"),
("wgpu-final-present-input-commit-dec13","b644f3a0c8a2f059824ed97ada81ff3706905d675fb3dcabe38fcd09c2a6e737"),
("wgpu-mounted-scene-transport-dec13","f06dd1ed1ac53f2b3502ec1e02707fa47fbf12da7c144e4fddea7690979eb131"),
("wgpu-canvas-final-frame-commit-dec13","444f0d9144c202f3e26d37c63965529eb68624a42b069c3f91b6d65c08b641cc"),
("wgpu-canvas-staged-hit-custody-dec13","9a8ae3d1a9f6d38b52c7e4b6112aa78d189d70a54c63c0c81c4d96068ecd21ce"),
("wgpu-canvas-mounted-painter-payload-dec13-coordinator","a8c9d531cddec15756943b6647f972b73dfaef8198ca8c9b0612d1123c361efc")]
H = lambda data: sha256(data).hexdigest()
files = collections.defaultdict(list)
for index, (name, digest) in enumerate(items, 1):
    raw = (G / (name + ".zip")).read_bytes()
    assert H(raw) == digest
    with ZipFile(G / (name + ".zip")) as z:
        assert z.testzip() is None
        m = json.loads(z.read("stage.json"))
        for path, base in m["bases"].items():
            files[path].append((index, base, z.read("tree/" + path)))
assert len(files) == 83 and sum(len(v) > 1 for v in files.values()) == 18
bases, outputs = {}, {}
for path, variants in files.items():
    distinct = {base for _, base, _ in variants}
    if len(distinct) > 1:
        assert "wgpu-frame-job-unit" in path and len(distinct) == 2
        old, new = variants
        assert (old[0], new[0]) == (1, 6)
        peer_sha = old[1]
        with ZipFile(G / "wgpu-group-renderer-peer-dec13.zip") as z:
            assert H(z.read("peer/" + peer_sha)) == peer_sha
            ancestor = z.read("peer/" + peer_sha).decode()
        local = Path(path).read_text()
        old_line = "let step=run_frame_owner_turn(context,1,|_|{calls+=1;(if turn+1==turns{ActiveFrameStep::Complete(None)}else{ActiveFrameStep::Pending},false)});"
        new_line = "let step=run_frame_owner_turn(context,|_|{calls+=1;if turn+1==turns{ActiveFrameStep::Complete(None)}else{ActiveFrameStep::Pending}});"
        assert ancestor.count(old_line) == local.count(new_line) == 1
        assert ancestor.replace(old_line,new_line) == local
        candidate = new[2].decode()
        assert candidate.count(new_line) == 1
        candidate = candidate.replace(new_line,old_line)
        assert candidate.count("frame_effects: Default::default()") == 4
        bases[path] = peer_sha
        outputs[path] = candidate.encode()
    else:
        bases[path] = variants[0][1]
        outputs[path] = variants[-1][2]
        if len(variants) > 1:
            assert all(base == bases[path] for _, base, _ in variants)
for digest, archive in [
("dcd179bb545d68248c0fb0659d504e024bac7c2c4e5b0ad21b4d9d9302576f29","wgpu-group-renderer-peer-dec13"),
("2012c3e82f00aae111a7b11c76d2c6bacf8690e8e06e827beb73ec8347e16a1f","wgpu-canvas-mounted-painter-payload-dec13-peer")]:
    with ZipFile(G / (archive + ".zip")) as z:
        assert H(z.read("peer/" + digest)) == digest
def body(fragment):
    matches = [v.decode() for p,v in outputs.items() if fragment in p]
    assert len(matches) == 1, (fragment,len(matches))
    return matches[0]
assert "PrimitiveBacking" in body("draw-list-and-retained-output")
assert "group_cut" in body("frame-build/🦀️.rs") and "frame_effects" in body("frame-build/🦀️.rs")
assert "pub fn prepared_mut" in body("frame-output/🦀️.rs")
present = body("present-step-inner/🦀️.rs")
assert "acknowledge_presented_input_after" in present
assert "prepared frame scene effects require platform acceptance" not in present
interaction = body("scene-interaction/🦀️.rs")
assert "paint_retained_slot_step" in interaction and "staged_hit" in interaction
assert "admit_retained_frame_handoff" in interaction
assert "has_staged_hit_reservations" in body("app-runtime/🦀️.rs")
manifest = dict(version=1,id="wgpu-nine-stage-composed-dec13",lane="agent",title="Compose Nine Guarded WGPU Stages",bases=bases,components=dict(items),outputs={p:H(b) for p,b in outputs.items()},note="Candidate; peer hash guards; no linked build")
out = G / "wgpu-nine-stage-composed-dec13.zip"
with ZipFile(out,"w",ZIP_DEFLATED) as z:
    for name,data in sorted({"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),**{"tree/"+p:b for p,b in outputs.items()}}.items()):
        z.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
with ZipFile(out) as z:
    assert z.testzip() is None
    assert all(H(z.read("tree/"+p)) == H(b) for p,b in outputs.items())
rust = [(p,b) for p,b in outputs.items() if p.endswith(".rs")]
code = "\n".join("mod stage_%d {\n%s\n}" % (i,b.decode()) for i,(_,b) in enumerate(rust))
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Zparse-crate-root-only","-"],input=code,text=True,stdout=subprocess.DEVNULL,check=True)
print(json.dumps(dict(archive=str(out),sha256=H(out.read_bytes()),paths=len(files),overlaps=18,parsed=len(rust)),ensure_ascii=False))
