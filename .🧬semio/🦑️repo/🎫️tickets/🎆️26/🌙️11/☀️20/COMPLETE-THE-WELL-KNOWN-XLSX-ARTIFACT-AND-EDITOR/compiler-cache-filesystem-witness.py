"""🔬️ Prove the native selected lsof wire on an isolated APFS image."""

import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


def observe(selector, path):
    """🎛️ Captures a mounted filesystem or exact directory witness."""
    run = subprocess.run(
        ["lsof", "-nP", "-F0pcfatn", selector, "--", str(path)],
        capture_output=True, text=True, timeout=10,
    )
    return {"status": run.returncode, "signal": None, "reason": "exit", "stdout": run.stdout, "stderr": run.stderr}


def main():
    """🧪️ Checks own read-only custody and an independently opened foreign file."""
    generated = Path(__file__).parent / "🗑️generated"
    generated.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="census-", dir=generated) as work:
        work = Path(work).resolve()
        root = work / "m"
        image = work / "a.dmg"
        root.mkdir()
        subprocess.run(["hdiutil", "create", "-size", "128m", "-fs", "APFS", "-volname", "Semio XLSX Census", str(image)], check=True, capture_output=True, timeout=30)
        try:
            subprocess.run(["hdiutil", "attach", "-nobrowse", "-mountpoint", str(root), str(image)], check=True, capture_output=True, timeout=30)
            sample = root / "witness"
            sample.write_text("owned by the test", encoding="utf-8")
            directory = os.open(root, os.O_RDONLY | os.O_DIRECTORY)
            try:
                guard = {"selection": "filesystem", "pid": os.getpid(), "files": [{"fd": directory, "path": str(root), "type": "DIR"}]}
                clean = observe("+f", root)
                parent = os.open(work, os.O_RDONLY | os.O_DIRECTORY)
                try:
                    parent_guard = {"selection": "exact-files", "pid": os.getpid(), "files": [{"fd": parent, "path": str(work), "type": "DIR"}]}
                    exact_parent = observe("-f", work)
                finally:
                    os.close(parent)
                child = subprocess.Popen(
                    [sys.executable, "-I", "-c", "import sys; p=open(sys.argv[1]); print('ready',flush=True); sys.stdin.buffer.read()", str(sample)],
                    stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                )
                try:
                    assert child.stdout.readline().strip() == "ready"
                    busy = observe("+f", root)
                    assert f"p{child.pid}\0" in busy["stdout"]
                finally:
                    child.stdin.close()
                    child.wait(timeout=10)
                assert f"p{os.getpid()}\0" in clean["stdout"]
                report = generated / "compiler-cache-filesystem-witness.json"
                report.write_text(json.dumps({"guard": guard, "clean": clean, "busy": busy, "parentGuard": parent_guard, "exactParent": exact_parent}), encoding="utf-8")
                print(report)
            finally:
                os.close(directory)
        finally:
            if os.path.ismount(root):
                subprocess.run(["hdiutil", "detach", str(root)], check=True, capture_output=True, timeout=30)


if __name__ == "__main__":
    main()
