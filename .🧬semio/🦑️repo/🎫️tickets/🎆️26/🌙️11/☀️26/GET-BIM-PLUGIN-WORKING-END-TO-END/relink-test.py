"""⚖️ relink.py maps the recorded paths onto the unpacked lane, swaps the replaced archive and refuses a missing one. usage: python3 -I relink-test.py"""
import json, os, subprocess, sys, tempfile

here = os.path.dirname(os.path.abspath(__file__))
with tempfile.TemporaryDirectory() as work:
    def put(path, text=""):
        os.makedirs(os.path.dirname(work + "/" + path), exist_ok=True)
        open(work + "/" + path, "w", encoding="utf-8").write(text)
    put("kept/lane/pabc/out/libsemio_one-aaaa.rlib")
    put("kept/calls/k/loose/000-symbols.o")
    put("new/libsemio_one.rlib")
    put("wasm-component-ld", '#!/bin/sh\ncp "${1#@}" "' + work + '/seen"\n')
    os.chmod(work + "/wasm-component-ld", 0o755)
    put("kept/facts.json", json.dumps({"lanes": ["/gone/u/l/pabc"]}))
    put("kept/calls/k/call.json", json.dumps({"argv": [work + "/wasm-component-ld"], "expanded": ["ld", "/tmp/x/symbols.o", "/gone/u/l/pabc/out/libsemio_one-aaaa.rlib", "-o", "/gone/out.wasm"], "loose": {"/tmp/x/symbols.o": "000-symbols.o"}}))
    run = lambda *extra: subprocess.run([sys.executable, "-I", here + "/relink.py", work + "/kept", work + "/out.wasm", *extra], capture_output=True, text=True)
    done = run("semio_one=" + work + "/new/libsemio_one.rlib")
    assert done.returncode == 0, done.stdout + done.stderr
    seen = open(work + "/seen", encoding="utf-8").read().split("\n")
    kept = work + "/kept"
    assert seen == [kept + "/calls/k/loose/000-symbols.o", work + "/new/libsemio_one.rlib", "-o", work + "/out.wasm"], seen
    assert run("semio_other=" + work + "/new/libsemio_one.rlib").returncode == 1
    os.remove(work + "/kept/lane/pabc/out/libsemio_one-aaaa.rlib")
    assert run("--check").returncode == 1
print("ok")
