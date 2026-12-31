"""🔴️ The counter-test of `stage-joint-build.py`: the same stage with live's two old behaviours put back (descriptors only from a green job, no `--keep-going` for a build). Its tests MUST fail. Never to be landed."""
import json, os, shutil
H = os.path.expanduser("~/.local/share/semio/")
G, N = H + "one-carried-job-describes-many-components-stage", "one-carried-job-describes-many-components-red-CHECK-ONLY-stage"
if os.path.exists(H + N):
    shutil.rmtree(H + N)
shutil.copytree(G, H + N)
O = H + N + "/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/"
for path, old, back in (("👷️worker/🟦️.ts", "named.target!==undefined&&(streams.exitCode===0||tool!==undefined),found=wanted&&tool", "named.target!==undefined&&streams.exitCode===0,found=wanted&&tool"), ("🧳️carried-source/🟦️.ts", '...values.action==="test"?[]:["--keep-going"]', '...values.action==="check"?["--keep-going"]:[]')):
    held = open(O + path, encoding="utf8").read()
    assert held.count(old) == 1, path
    open(O + path, "w", encoding="utf8").write(held.replace(old, back))
stage = json.load(open(H + N + "/stage.json"))
stage.update({"id": N, "title": "CHECK ONLY, never land: the joint build with live's two old behaviours"})
json.dump(stage, open(H + N + "/stage.json", "w"), ensure_ascii=False, indent=1)

M = "one-carried-job-describes-many-components-no-demand-red-CHECK-ONLY-stage"
if os.path.exists(H + M):
    shutil.rmtree(H + M)
shutil.copytree(G, H + M)
path = O.replace(N, M) + "👷️worker/🟦️.ts"
held = open(path, encoding="utf8").read()
assert held.count("       if(streams.exitCode===0)tool?.demand();\n") == 1
open(path, "w", encoding="utf8").write(held.replace("       if(streams.exitCode===0)tool?.demand();\n", ""))
stage = json.load(open(H + M + "/stage.json"))
stage.update({"id": M, "title": "CHECK ONLY, never land: the joint build without its demand for the files of every component"})
json.dump(stage, open(H + M + "/stage.json", "w"), ensure_ascii=False, indent=1)
