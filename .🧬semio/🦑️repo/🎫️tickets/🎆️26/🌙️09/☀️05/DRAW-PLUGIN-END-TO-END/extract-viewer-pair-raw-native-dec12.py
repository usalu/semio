#!/usr/bin/env python3
"""🖼️ Extract the actual mounted replacement pair for the renderer oracle."""
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
prior = generated / "viewer-paired-image-reference"
mounted = prior / "mounted"
stage = generated / "draw-viewer-paired-image-reference-dec12.zip"
root = mounted / "🦀️.rs"
tests = mounted / "🧪️tests/🔬️unit/🦀️.rs"
response = prior / "semio_s_artifact_draw_drawing_scene_mounted.rsp"
for path, digest in ((stage,"5171c60e63e2c4556d035ab2fdc307caa8a4b9228d7bd6febd24c48845ff7143"), (root,"54a64367057dabce280aa395370a85b8548fa31909fdcc72d28be66f7ed618e2"), (tests,"b67fff3fda2221bc28f4b2c57e1f0f4564485f2d20a12e65ecb810cf105575a2"), (response,"ca79c0c62cb996452dd1c325193df07ed29aa840e536b72a4b9d33170f6c9556")):
    assert hashlib.sha256(path.read_bytes()).hexdigest() == digest, path
code = tests.read_text()
needle = 'let original=pair(old_render).expect("first pair");'
assert code.count(needle) == 1
code = code.replace(needle, needle + '\n use semio_plugin::ScenePageSource; let original_raw=with_viewer_lanes(old_render,|a,b,_|(a.lane.page_text(0..a.lane.len()).unwrap().to_string(),b.lane.page_text(0..b.lane.len()).unwrap().to_string())).unwrap();')
needle = 'assert!(observed&&complete);let replaced=pair(new_render).expect("new pair");'
assert code.count(needle) == 1
code = code.replace(needle, needle + '\n let replaced_raw=with_viewer_lanes(new_render,|a,b,_|(a.lane.page_text(0..a.lane.len()).unwrap().to_string(),b.lane.page_text(0..b.lane.len()).unwrap().to_string())).unwrap(); println!("DRAW_VIEWER_PAIR={}",serde_json::json!({"old":[original_raw.0,original_raw.1],"new":[replaced_raw.0,replaced_raw.1]}));')
probe = generated / "viewer-pair-raw-test.rs"
probe.write_text(code)
def rewrite(match):
    target = mounted / match.group(1)
    if match.group(1) == "🧪️tests/🔬️unit/🦀️.rs": target = probe
    return '#[path = ' + json.dumps(str(target), ensure_ascii=False) + ']'
source = re.sub(r'#\[path\s*=\s*"([^"]+)"\]', rewrite, root.read_text())
binary = generated / "viewer-pair-raw-test"
cmd = ["repo","tools","exec","--light","rustc","--","--edition=2024","--crate-name","semio_s_artifact_draw_drawing_scene_mounted","-A","warnings","--emit=link","-C","debuginfo=0","-o",str(binary),"-","@"+str(response),"--test"]
subprocess.run(cmd,input=source,text=True,check=True,timeout=180,env={**os.environ,"TMPDIR":str(generated)})
manifest = Path.cwd()/"✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/📦️packages/🦀️rust"
run = subprocess.run([str(binary),"mounted_viewer_pair_replaces_same_asset_without_mixing","--nocapture","--test-threads=1"],text=True,capture_output=True,check=True,timeout=120,env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest)})
print(run.stdout,flush=True)
lines = [line.split("DRAW_VIEWER_PAIR=",1)[1] for line in run.stdout.splitlines() if "DRAW_VIEWER_PAIR=" in line]
assert len(lines) == 1 and "1 passed; 0 failed" in run.stdout
payload = json.loads(lines[0])
assert set(payload)=={"old","new"}
(generated / "viewer-pair-raw-input.json").write_text(json.dumps(payload,ensure_ascii=False))
