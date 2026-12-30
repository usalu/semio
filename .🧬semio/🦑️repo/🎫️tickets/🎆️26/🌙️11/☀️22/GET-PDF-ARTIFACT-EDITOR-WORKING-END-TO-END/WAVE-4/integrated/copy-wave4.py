"""🧪️ Makes the compile copy of wave 4 in ~/.l/3f08/w4: a full root of copy-on-write clones with wave4.patch applied (argument "live": the live tree as it is, once wave 4 has landed); PDF manifests address crates outside the plugin in the live tree so their compiled units are reused."""
import ctypes, os, re, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); R = os.path.abspath(os.path.join(HERE, *[".."] * 9)); C = os.path.expanduser("~/.l/3f08/w4"); PDF = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf"
lib = ctypes.CDLL(None, use_errno=True)
def clone(s, d):
    if lib.clonefile(os.fsencode(s), os.fsencode(d), 1) != 0: raise OSError(ctypes.get_errno(), s)
shutil.rmtree(C, ignore_errors=True); os.makedirs(C)
for scope in ("✏️s", "🧰️framework", "🌎️hub", "🎓️teaching", "♻️mit-bestand", "🏢️semio-tech", ".cargo"): clone(f"{R}/{scope}", f"{C}/{scope}")
for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "rustfmt.toml", "📋️build-owners.json", "📋️project.json"): shutil.copy2(f"{R}/{name}", f"{C}/{name}")
if sys.argv[1:] != ["live"]:
    r = subprocess.run(["patch", "-p1", "-F0", "--batch", "--forward", "--no-backup-if-mismatch", "-d", C], stdin=open(os.path.join(HERE, "wave4.patch"), "rb"), capture_output=True, text=True, errors="replace")
    assert r.returncode == 0, r.stdout[-2000:]
live = f"{R}/{PDF}"; dst = f"{C}/{PDF}"; count = 0
for root, dirs, files in os.walk(dst):
    dirs[:] = [d for d in dirs if d not in ("target", "node_modules")]
    if "Cargo.toml" not in files: continue
    p = os.path.join(root, "Cargo.toml"); here = os.path.normpath(os.path.join(live, os.path.relpath(root, dst)))
    def sub(m):
        t = os.path.normpath(os.path.join(here, m.group(1)))
        return m.group(0) if t == live or t.startswith(live + "/") else '"' + t + '"'
    s = open(p, encoding="utf8").read(); u = re.sub(r'"((?:\.\./)+[^"]*)"', sub, s)
    if u != s: open(p, "w", encoding="utf8").write(u); count += 1
print("copy at", C, "manifests rewritten", count)
