from pathlib import Path
import json
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
assemble = ticket / "nest-release/assemble.py"
with tempfile.TemporaryDirectory(dir=generated) as work:
    root = Path(work)
    inputs = [root / name for name in ("two", "three")]
    bundle = "assets/editor-Ab123Cd4.js"
    html = '<html><head><meta charset="UTF-8" /><title>Editor</title></head><body></body></html>'
    runtime = b'export const operation = "nest";\n'
    for source in inputs:
        (source / "assets").mkdir(parents=True)
        (source / "index.html").write_text(html, encoding="utf-8")
        (source / bundle).write_bytes(runtime)
    picture = root / "preview.png"
    picture.write_bytes(b"fixture")
    definition = root / "site.json"
    definition.write_text(json.dumps({"icon": picture.name, "editors": [{"picture": picture.name}]}), encoding="utf-8")

    def build(name):
        return subprocess.run([sys.executable, str(assemble), *(str(source) for source in inputs), str(root / name), str(definition)], capture_output=True, text=True)

    repeated = subprocess.run(
        [sys.executable, str(assemble), str(inputs[0]), str(inputs[0]), str(root / "both"), str(definition)],
        capture_output=True, text=True,
    )
    assert repeated.returncode != 0 and "separate managed browser outputs" in repeated.stderr
    assert not (root / "both").exists()

    result = build("clean")
    assert result.returncode == 0, result.stdout + result.stderr
    assert (root / "clean" / bundle).read_bytes() == runtime
    for route in ("2d", "3d"):
        assert (root / "clean" / route / "index.html").is_file()

    if sys.platform != "win32":
        (inputs[1] / bundle).unlink()
        (inputs[1] / bundle).symlink_to(inputs[0] / bundle)
        result = build("linked-bundle")
        assert result.returncode != 0 and "browser asset is not an owned file" in result.stderr
        (inputs[1] / bundle).unlink()
        (inputs[1] / bundle).write_bytes(runtime)

    forbidden = b'export const endpoint = "http://127.0.0.1:7777";\n'
    for source in inputs:
        (source / bundle).write_bytes(forbidden)
    result = build("bad-bundle")
    assert result.returncode != 0 and "local address" in result.stdout, result.stdout + result.stderr
    assert (root / "bad-bundle" / bundle).read_bytes() == forbidden

    for source in inputs:
        (source / bundle).write_bytes(runtime)
        (source / "index.html").write_text(
            html.replace("</head>", '<script type="module">import { injectIntoGlobalHook } from "./dev.js";</script></head>'),
            encoding="utf-8",
        )
    result = build("bad-entry")
    assert result.returncode != 0 and "development entry" in result.stderr, result.stdout + result.stderr

print("PASS release assembly preserves hashed bundles, rejects loopback addresses and refuses development entries")
