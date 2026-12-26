"""⚖️ admission-size-check.py sums each package's direct dependencies, external and optional-but-enabled ones included, and refuses past the limit. usage: python3 -I admission-size-check-test.py"""
import os, subprocess, sys, tempfile

here = os.path.dirname(os.path.abspath(__file__))
with tempfile.TemporaryDirectory() as tree:
    entry = "🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust"
    def put(folder, text):
        os.makedirs(tree + "/" + folder, exist_ok=True)
        open(tree + "/" + folder + "/Cargo.toml", "w", encoding="utf-8").write(text)
    put(entry, '[package]\nname = "root"\n[dependencies]\nleaf = { path = "../../../../../../leaf" }\noutside = "1"\nunused = { version = "1", optional = true }\n')
    put("leaf", '[package]\nname = "leaf"\n')
    run = lambda limit: subprocess.run([sys.executable, "-I", here + "/admission-size-check.py", tree, str(limit)], capture_output=True, text=True)
    fits = run(60000)
    assert fits.returncode == 0 and "2 packages" in fits.stdout and "2 dependencies, root" in fits.stdout, fits.stdout + fits.stderr
    lane = os.path.expanduser("~/.l/3f08/x/p-16c1dec9/m/u/l/q000000/wasm32-wasip2/prototype/build/")
    size = sum(len(f"{lane}{name}/{'0' * 16}/out/lib{name}-{'0' * 16}.rmeta".encode()) for name in ("leaf", "outside"))
    assert f"{size} bytes, 2 dependencies, root" in fits.stdout, fits.stdout
    assert run(size).returncode == 0 and run(size - 1).returncode == 1
print("ok")
