"""⏱️ Measures a real pinned warm-tool launch with the checkout identified independently of the caller directory."""
from pathlib import Path
import json
import subprocess
import sys
import tempfile
import time

t = Path(__file__).resolve().parent
root = next(p for p in t.parents if (p / "Cargo.toml").is_file())
rows = []
for binary in sys.argv[1:]:
    start = time.monotonic()
    process = subprocess.Popen([binary, "--repo", str(root), "--lang=en", "tools", "exec", "--light", "bun", "--", "--version"],
                               cwd=tempfile.gettempdir(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    try:
        out, err = process.communicate(timeout=6)
        row = dict(code=process.returncode, stdout=out.strip(), stderr=err.strip()[-450:])
    except subprocess.TimeoutExpired:
        process.kill()
        row = dict(code="timeout")
    rows.append(dict(binary=binary,elapsedMs=round((time.monotonic()-start)*1000),**row))
(t / "🗑️generated/native-warm-user-public.json").write_text(json.dumps(rows,ensure_ascii=False,indent=2))
for row in rows:
    print(row["code"], row["elapsedMs"], row.get("stdout", "")[:120], row.get("stderr", "")[-160:])
