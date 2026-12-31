#!/usr/bin/env python3
"""🧪️ mesh-42-rollout-trial.py <mirror with mesh 42 laid>: how mesh 42 gets onto a machine, played in a scratch folder with made-up store and keys.

The running helper is a process that loaded the older text and then lives on while the files below it change, as on a worker. Kernel lock: no network, no launchctl, no real store, writes only below the scratch folder; the service step is left out (`service:false`).
Exit 0: every expectation held; 1: one did not."""
import json, os, re, shutil, subprocess, sys, tempfile, glob
MIRROR = os.path.realpath(sys.argv[1]); LIVE = "/Users/ueli/Documents/semio/"
STAGE = os.path.expanduser("~/.local/share/semio/mesh-42-stage")
M = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh"
BUN = glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a*/bun"))[0]
ROOT = os.path.realpath(tempfile.mkdtemp(prefix="mesh-roll-"))
LOCK = f'(version 1)(allow default)(deny network*)(deny process-exec (literal "/bin/launchctl"))(deny file-read* file-write* (subpath "/Users/Shared/semio-store"))(deny file-write* (subpath "/Users") (subpath "/private"))(allow file-write* (subpath "{ROOT}"))'
LOOP = "const m=await import(process.argv[2]);for await(const line of console){if(line==='end')process.exit(0);let row;try{const r=m.meshProvisionV1({storeRoot:process.argv[4],originId:'trial',directory:process.argv[3],worktree:process.argv[5],service:false});row={ok:true,notices:r.notices.map(n=>n.key)};}catch(e){row={ok:false,error:String(e.message??e).slice(0,300)};}console.log(JSON.stringify(row));}"
broken = []
files = [os.path.relpath(os.path.join(b, n), STAGE + "/tree") for b, _, names in os.walk(STAGE + "/tree") for n in names]
def check(name, holds, seen=""):
    print(("holds   " if holds else "BROKEN  ") + name + (f" | {seen}" if seen != "" else ""), flush=True)
    if not holds: broken.append(name)
def lay(source, number=None):
    for path in files:
        target, origin = f"{MIRROR}/{path}", f"{source}/{path}"
        assert os.path.realpath(os.path.dirname(target)).startswith(MIRROR), path
        if os.path.lexists(target): os.remove(target)
        if os.path.exists(origin): shutil.copyfile(origin, target)
    if number:
        for path, pattern in ((f"{MIRROR}/{M}/🟨️.mjs", r"(meshGateVersionV1=)\d+"), (f"{MIRROR}/{M}/🧬️schema/🔣️.json", r'("gateVersion": *)\d+')):
            text = open(path).read(); changed = re.sub(pattern, rf"\g<1>{number}", text, count=1); assert changed != text or str(number) in text; open(path, "w").write(changed)
class Helper:
    def __init__(self, place):
        env = {"PATH": "/usr/bin:/bin:/usr/sbin", "HOME": ROOT + "/home", "TMPDIR": ROOT + "/tmp", "LANG": "en_US.UTF-8", "BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0"}
        self.child = subprocess.Popen(["/usr/bin/sandbox-exec", "-p", LOCK, BUN, ROOT + "/loop.mjs", f"{MIRROR}/{M}/🟨️.mjs", place, ROOT + "/store", ROOT + "/tree"], cwd=ROOT, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(ROOT + "/err.txt", "a"), text=True)
    def round(self):
        self.child.stdin.write("round\n"); self.child.stdin.flush(); line = self.child.stdout.readline()
        return json.loads(line) if line else {"ok": False, "error": open(ROOT + "/err.txt").read()[-600:]}
    def end(self): self.child.stdin.write("end\n"); self.child.stdin.close(); self.child.wait(20)
def number(place):
    try: return int(re.search(r"export const meshGateVersionV1=(\d+)", open(place + "/mesh.mjs").read())[1])
    except (OSError, TypeError): return None
def schema(place): return json.load(open(place + "/mesh-schema.json"))["definitions"]["Policy"]["const"]["gateVersion"]
def new_script(place): return "SEMIO_TEST_SANDBOX" in open(place + "/mesh.sh").read()
def loads(place):
    ran = subprocess.run(["/usr/bin/sandbox-exec", "-p", LOCK, BUN, "-e", f"const m=await import({json.dumps(place + '/mesh.mjs')});console.log(m.meshGateVersionV1)"], cwd=ROOT, env={"PATH": "/usr/bin:/bin", "HOME": ROOT + "/home", "TMPDIR": ROOT + "/tmp", "BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0"}, capture_output=True, text=True, timeout=60)
    return ran.stdout.strip() or ran.stderr[-300:]
try:
    for folder in ("home", "tmp", "store/v1", "tree"): os.makedirs(f"{ROOT}/{folder}")
    open(ROOT + "/loop.mjs", "w").write(LOOP)
    a, b, fresh = ROOT + "/a", ROOT + "/b", ROOT + "/c"
    lay(LIVE); same = Helper(a); seen = same.round()
    check("41 installs itself", seen["ok"] and number(a) == 41, seen); check("and loads from its folder", loads(a) == "41", loads(a))
    lay(LIVE, 39); behind = Helper(b); seen = behind.round(); check("a helper with 39 in memory installs 39", number(b) == 39, seen)
    lay(LIVE, 40); other = Helper(b); other.round(); other.end(); check("40 is put beside it by another process", number(b) == 40)
    keys = {p: open(f"{a}/{p}", "rb").read() for p in os.listdir(a) if os.path.isfile(f"{a}/{p}") and ("key" in p or p == "sshd_config")}
    lay(STAGE + "/tree")
    seen = behind.round(); check("landing alone: a helper behind the installed number stays at 40", number(b) == 40, seen)
    seen = same.round(); check("landing alone: a helper equal to the installed number installs 42 by itself", number(a) == 42, {"number": number(a), "schema": schema(a), "start script new": new_script(a), **seen})
    check("what such a helper wrote loads", loads(a) == "42", loads(a))
    seen = same.round(); check("its next round leaves 42", seen["ok"] and number(a) == 42 and schema(a) == 42, {"start script new": new_script(a)})
    new = Helper(b); seen = new.round()
    check("`provision` in a new process installs 42 over 40", seen["ok"] and number(b) == 42 and schema(b) == 42 and new_script(b), seen); check("and it loads", loads(b) == "42", loads(b))
    seen = behind.round(); check("the old helper's next round keeps program and schema 42", seen["ok"] and number(b) == 42 and schema(b) == 42, seen)
    print("observed the old helper's round leaves the start script:", "new" if new_script(b) else "OLD (it writes its own back)")
    check("and it still loads", loads(b) == "42", loads(b))
    seen = new.round(); check("a second round of 42 changes nothing", seen["ok"] and number(b) == 42)
    check("keys and sshd settings are untouched by 42", all(open(f"{a}/{p}", "rb").read() == text for p, text in keys.items()), sorted(keys))
    direct = Helper(fresh); seen = direct.round(); direct.end(); check("a machine without a mesh gets 42", number(fresh) == 42 and loads(fresh) == "42", seen)
    lay(LIVE, 41); back = Helper(b); back.round(); back.end(); check("the old text as 41 does NOT come back over 42", number(b) == 42)
    lay(LIVE, 43); back = Helper(b); seen = back.round(); back.end(); check("the old text renumbered 43 comes back over 42", number(b) == 43 and schema(b) == 43 and loads(b) == "43", seen)
    for helper in (same, behind, new): helper.end()
finally:
    lay(STAGE + "/tree")
    if broken: print("left for reading:", ROOT)
    else: shutil.rmtree(ROOT)
print("exit", 1 if broken else 0, broken or ""); sys.exit(1 if broken else 0)
