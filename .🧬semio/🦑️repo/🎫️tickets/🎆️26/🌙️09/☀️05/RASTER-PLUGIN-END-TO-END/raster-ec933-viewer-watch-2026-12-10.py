from pathlib import Path
from urllib.request import urlopen
from urllib.error import URLError
import hashlib, json, os, subprocess, time

digest = "ec93333442c13c2b6d008ca9156358b73291af260af7cf294728e78d0caed5ee"
held = Path("/Users/ueli/.lv/o/3f08/c/ec93333442c1")
guest = Path(".cache/b/p/m/c") / digest / "browser/prototype/modules/🖨️raster"
launcher = Path(".cache/f/runs/20261210T174413356Z-28584-0ripyu/run.json")
endpoint = f"http://127.0.0.1:{int(os.environ.get('RASTER_STANDARD_PORT', '6162'))}"
ticket = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END")
for _ in range(720):
    if json.loads(launcher.read_text()).get("state") == "failed":
        raise SystemExit("standard Raster launcher failed before readiness")
    try:
        if (guest / "🧾️sources.json").is_file() and (guest / ".semio-artifact.json").is_file():
            with urlopen(endpoint + "/?plugin=raster&renderer=wgpu&example=demo", timeout=2) as reply:
                if reply.status == 200:
                    break
    except (TimeoutError, URLError):
        pass
    time.sleep(5)
else:
    raise SystemExit("standard Raster readiness timed out")
sources = json.loads((guest / "🧾️sources.json").read_text())
receipt = json.loads((guest / "🧾️receipt.json").read_text())
rows = sources["rows"]
canonical = json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode()
assert hashlib.sha256(canonical).hexdigest() == sources["sourceTreeDigest"] == receipt["sourceTreeDigest"]
assert receipt["pluginId"] == "raster" and receipt["profile"] == "prototype"
source_rows = dict(rows)
for item in [
    "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
    "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/📥️mutation/🦀️.rs",
]:
    actual = hashlib.sha256((held / item).read_bytes()).hexdigest()
    assert source_rows[item] == actual, (item, source_rows[item], actual)
    print("exact guest provenance", actual, item, flush=True)
subprocess.run(["repo", "tools", "exec", "--light", "python", "--", str(ticket / "raster-wgpu-http-attest-2026-12-10.py"), digest, "--guest-digest", digest, "--url", endpoint], check=True)
env = {**os.environ, "RASTER_WGPU_VIEWER_TRANSFER_TRACE": "1", "RASTER_WGPU_VIEWER_EDITED": "1"}
os.execvpe("repo", ["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "wgpu-raster-viewer-smoke-2026-12-10.ts"), endpoint + "/?plugin=raster&renderer=wgpu&example=demo"], env)
