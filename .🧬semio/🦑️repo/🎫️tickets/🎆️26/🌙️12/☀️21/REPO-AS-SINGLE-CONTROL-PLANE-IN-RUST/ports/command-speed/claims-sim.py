"""🧪️ Applies apply.py, apply-local.py and apply-claims.py to copies of the touched files: python3 -I -B claims-sim.py <new or own scratch folder>."""
import os, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
while not os.path.exists(os.path.join(REPO, "CLAUDE.md")):
    REPO = os.path.dirname(REPO)
T = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/command-speed"
SIM = os.path.join(os.path.abspath(sys.argv[1]), "tree")
shutil.rmtree(SIM, ignore_errors=True)
os.makedirs(SIM)
open(os.path.join(SIM, "CLAUDE.md"), "w").close()
paths = set()
for name in ("apply.py", "apply-local.py", "apply-claims.py"):
    source = open(os.path.join(REPO, T, name), encoding="utf-8").read().replace("\nmain()\n", "\n")
    scope = {"__file__": os.path.join(REPO, T, name), "__name__": "x"}
    exec(compile(source, name, "exec"), scope)
    paths |= {row[0] for row in scope["HUNKS"]}
    os.makedirs(os.path.join(SIM, T), exist_ok=True)
    shutil.copy(os.path.join(REPO, T, name), os.path.join(SIM, T, name))
paths.add("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json")
for path in paths:
    if os.path.exists(os.path.join(REPO, path)):
        os.makedirs(os.path.dirname(os.path.join(SIM, path)), exist_ok=True)
        shutil.copy(os.path.join(REPO, path), os.path.join(SIM, path))
for name in ("apply.py", "apply-local.py", "apply-claims.py", "apply-claims.py --check"):
    words = name.split()
    out = subprocess.run([sys.executable, "-I", "-B", os.path.join(SIM, T, words[0]), *words[1:]], capture_output=True, text=True)
    print("==", name, out.returncode)
    print("\n".join(line for line in out.stdout.splitlines() if words[0] == "apply-claims.py" or "would" not in line and "changed " not in line) or "(ok)")
    print(out.stderr[-2000:])
