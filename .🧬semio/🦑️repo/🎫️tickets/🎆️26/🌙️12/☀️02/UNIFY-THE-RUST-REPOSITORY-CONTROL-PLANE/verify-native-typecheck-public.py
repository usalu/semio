import os
from pathlib import Path
import signal
import subprocess
import sys
import time

native, retained, ticket, root = map(Path, sys.argv[1:5])
root = root.resolve()
area = ticket / "🗑️generated" / "cs" / "typecheck-public"
area.mkdir(parents=True, exist_ok=True)
source = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🟦️.ts"
env = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_TYPECHECK_CACHE": str(area / "cache")}
opaque = area / "--named.ts"
opaque.write_text("export const value = true;\n")

def invoke(binary, args, cwd=root):
    return subprocess.run([binary, "--repo", root, "typecheck", *args], cwd=cwd,
                          env=env, capture_output=True, timeout=40)

def messages(output):
    return [line for line in output.decode().splitlines() if line and not line.startswith((
        "Run ", "Lauf ", "typecheck: reading workspace importers", "typecheck: lese Importeure im Workspace"))]

checks = [
    (["--dry-run", "--json", str(source)], root, 0),
    (["--dry-run", "--lang=de", "--no-importers", "🟦️.ts"], source.parent, 0),
    (["--dry-run", "--lang=de", "no-typecheck-source.ts"], root, 2),
    (["--dry-run", "--json", "--declarations"], root, 0),
    (["--dry-run", "--no-importers", "--", opaque.name], area, 0),
]
for args, cwd, exit_code in checks:
    reference = invoke(retained, args, cwd)
    actual = invoke(native, args, cwd)
    if actual.returncode != exit_code or actual.returncode != reference.returncode or actual.stdout != reference.stdout or messages(actual.stderr) != messages(reference.stderr):
        raise SystemExit((args, reference.returncode, actual.returncode, reference.stdout == actual.stdout, messages(reference.stderr), messages(actual.stderr)))
    print("equal", actual.returncode, len(actual.stdout), len(actual.stderr))

started = time.monotonic()
with subprocess.Popen([native, "--repo", root, "typecheck", "--dry-run", "--no-importers", "--json", "."],
                      cwd=root, env={**env, "SEMIO_LANGUAGE": "de"}, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
    time.sleep(0.08)
    if child.poll() is not None:
        raise SystemExit("Native traversal exited before cancellation could be observed")
    child.send_signal(signal.SIGINT)
    stdout, stderr = child.communicate(timeout=10)
    if child.returncode != 2 or stdout or "Die Typprüfung wurde abgebrochen" not in stderr.decode():
        raise SystemExit((child.returncode, stdout, stderr))
print(f"cancelled in {(time.monotonic() - started) * 1000:.0f} ms with zero stdout")
