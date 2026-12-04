"""📋 Verify public Rust/Go test-file planning against the retained command."""

import json
import os
from pathlib import Path
import subprocess
import sys
import time

native, retained, area = map(Path, sys.argv[1:4])
root = Path.cwd()
go = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🪟️msvc/📦️packages/🐹️go/path_test.go"
tracked_cargo = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/viewer-capture-replay/replay.rs"
rust = area / "cargo" / "custom.rs"
rust.parent.mkdir(parents=True, exist_ok=True)
rust.write_text("#[test]\nfn prove_plan() {}\n")
rust.with_name("Cargo.toml").write_text('[package]\nname = "example"\nversion = "0.1.0"\n[workspace]\nmembers = ["."]\n[[test]]\nname = "entry"\npath = "custom.rs"\n')
unclaimed = area / "orphan_test.go"
unclaimed.write_text("package orphan\n")
proof = [
    ("go", go.parent, ["--json", go.name, go], 0),
    ("cargo", root, ["--json", rust], 0),
    ("cargo-tracked", tracked_cargo.parent, ["--json", tracked_cargo.name], 0),
    ("german", root, ["--lang=de", go, rust], 0),
    ("refusal", root, ["--lang=de", unclaimed], 2),
]
for name, cwd, args, expected in proof:
    answers=[]
    for binary in (native, retained):
        env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_REPO_PROFILE":"1","SEMIO_TOOL_REPO":str(binary)}
        env.pop("SEMIO_SOURCE_SNAPSHOT_MODE",None)
        started=time.monotonic()
        result=subprocess.run([binary,"--repo",root,"test-file","--dry-run",*args],cwd=cwd,env=env,capture_output=True,timeout=140)
        label="native" if binary==native else "retained"
        (area/(name+"."+label+".stdout")).write_bytes(result.stdout)
        (area/(name+"."+label+".stderr")).write_bytes(result.stderr)
        assert result.returncode==expected,(name,label,result.stderr.decode())
        active=b"cli.native.served" in result.stderr
        assert active==(binary==native),(name,label,result.stderr.decode())
        print(json.dumps({"case":name,"engine":label,"milliseconds":round((time.monotonic()-started)*1000),"exit":result.returncode}),flush=True)
        if expected==0: answers.append(result.stdout)
        else:
            marker=next((line for line in result.stderr.splitlines() if b"Kein Go-Modulmanifest" in line),None)
            assert marker is not None,result.stderr.decode()
            answers.append(marker)
    assert answers[0]==answers[1],(name,answers)
    if name in ("go","cargo","cargo-tracked"):
        rows=json.loads(answers[0])["files"]
        assert len(rows)==1 and rows[0]["mode"]==name.split("-")[0],(name,rows)
        selection=rows[0]["selection"]
        crate,target=("ticket-cad-captured-viewer-replay","captured_viewer_replay") if name=="cargo-tracked" else ("example","entry")
        assert selection["arguments"]==(["test","."] if name=="go" else [
            "cargo","--store=shared","--configuration=prototype","--","test","-p",crate,"--test",target]),selection
print("PASS public native/retained test-file plan and refusal parity")
