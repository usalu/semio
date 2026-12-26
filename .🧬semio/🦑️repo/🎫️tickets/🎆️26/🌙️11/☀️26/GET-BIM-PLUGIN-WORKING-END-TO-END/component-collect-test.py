"""⚖️ component-collect.py keeps the lane's libraries, metadata, unit graph and recorded calls, and leaves incremental data out. usage: python3 -I component-collect-test.py"""
import hashlib, json, os, subprocess, sys, tarfile, tempfile

here = os.path.dirname(os.path.abspath(__file__))
with tempfile.TemporaryDirectory() as work:
    def put(path, text=""):
        os.makedirs(os.path.dirname(work + "/" + path), exist_ok=True)
        open(work + "/" + path, "w", encoding="utf-8").write(text)
    lane, out = "img/u/l/pabc", "wasm32-wasip2/prototype/build/x/y/out/"
    put("snap/🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs", "pub const CHANNEL_VERSION: u32 = 27;\n")
    put(lane + "/lane.json", json.dumps({"origin": hashlib.sha256(os.path.realpath(work + "/snap").encode()).hexdigest()}))
    for name in ("libitoa-1.rlib", "libitoa-1.rmeta", "libsemio_hub_bim-2.rlib", "semio_hub_bim_component.wasm"):
        put(lane + "/" + out + name, name)
    put(lane + "/prototype/incremental/z.rlib")
    put("img/components/runs/r1/l/unit-graph-prototype-00.json", "{}")
    put("calls/k/call.json", "{}")
    put("calls/k/loose/000-a.o")
    for name in ("🔣️.json", "🛂️.descriptor.semio"):
        put("live/🌎️hub/🧩️compositions/🏙️bim/🧩️component/" + name, name)
    os.makedirs(work + "/out")
    subprocess.run([sys.executable, "-I", here + "/component-collect.py", work + "/snap", work + "/out/bim-component-t", work + "/out/bim-symbols-t", "0"], check=True,
                   env={**os.environ, "BIM_BUILD_IMAGE": work + "/img", "BIM_CALLS": work + "/calls", "BIM_LIVE_TREE": work + "/live", "KEEP_FLOOR_GIB": "0"})
    with tarfile.open(work + "/out/bim-lane-t.tar.gz") as archive:
        kept = sorted(archive.getnames())
    expected = sorted(["calls/k/call.json", "calls/k/loose/000-a.o", "facts.json", "lane/pabc/lane.json", "run/unit-graph-prototype-00.json"]
                      + ["lane/pabc/" + out + name for name in ("libitoa-1.rlib", "libitoa-1.rmeta", "libsemio_hub_bim-2.rlib")])
    assert kept == expected, kept
    assert open(work + "/out/bim-component-t/root/🌎️hub/🧩️compositions/🏙️bim/🧩️component/🔣️.json", encoding="utf-8").read() == "🔣️.json"
    assert open(work + "/out/bim-component-t/channel-version").read() == "27\n"
print("ok")
