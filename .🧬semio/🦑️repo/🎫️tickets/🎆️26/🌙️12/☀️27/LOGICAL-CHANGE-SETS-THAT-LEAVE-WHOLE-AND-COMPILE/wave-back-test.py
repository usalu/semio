"""🧪️ Plays `wave-back.py` on an invented store and checkout in a temporary folder: every verdict, the writes, a file that moves while it runs and a second run."""
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
START = int(time.mktime(time.strptime("2026-12-27T20:00:00", "%Y-%m-%dT%H:%M:%S")) * 1000)
box = tempfile.mkdtemp(prefix="wave-back-")
root, store, home = (os.path.join(box, name) for name in ("checkout", "store", "home"))
journals = {}


def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()


def event(origin, minute, path, text, base=None, executable=False, keep=True):
    if text is not None and keep:
        folder = os.path.join(store, "blobs", sha(text)[:2])
        os.makedirs(folder, exist_ok=True)
        open(os.path.join(folder, sha(text)), "w").write(text)
    row = {"hlc": f"{START + minute * 60000}-000000-{origin}", "path": path, "operation": "put" if text is not None else "delete", "base": base and sha(base)}
    if text is not None:
        row.update({"sha256": sha(text), "bytes": len(text), "executable": executable})
    journals.setdefault(origin, []).append(row)


def live(path, text):
    os.makedirs(os.path.dirname(os.path.join(root, path)), exist_ok=True)
    open(os.path.join(root, path), "w").write(text)


def now(path):
    file = os.path.join(root, path)
    return open(file).read() if os.path.isfile(file) else None


def write():
    for origin, rows in journals.items():
        folder = os.path.join(store, "origins", origin, "segments")
        os.makedirs(folder, exist_ok=True)
        open(os.path.join(folder, "1.jsonl"), "w").write("".join(json.dumps(row, ensure_ascii=False) + "\n" for row in rows))


def run(*extra):
    done = subprocess.run([sys.executable, "-I", os.path.join(HERE, "wave-back.py"), "g1-w", "2026-12-27T20:00:00", "--root", root, "--store", store, "--home", home, "--hub", "g1-server", *extra], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    return done.returncode, done.stdout.decode()


G = "a/🔁️replica/🥾️entry/x.ts"
event("g1-a", -90, "a/edit-on-head.ts", "one"); event("g1-w", 1, "a/edit-on-head.ts", "one plus", "one"); live("a/edit-on-head.ts", "one plus")
event("g1-a", -90, "a/old-base.ts", "v1"); event("g1-a", -60, "a/old-base.ts", "v2", "v1"); event("g1-w", 1, "a/old-base.ts", "v1 mine", "v1"); live("a/old-base.ts", "v1 mine")
event("g1-a", -90, "a/no-base.ts", "newest", executable=True); event("g1-w", 2, "a/no-base.ts", "stale"); live("a/no-base.ts", "stale")
event("g1-w", 2, "a/🧩️new.ts", "new here"); live("a/🧩️new.ts", "new here")
event("g1-a", -90, "a/deleted.ts", "was"); event("g1-a", -80, "a/deleted.ts", None); event("g1-w", 3, "a/deleted.ts", "was"); live("a/deleted.ts", "was")
event("g1-a", -90, "a/taken-away.ts", "needed"); event("g1-w", 3, "a/taken-away.ts", None, "needed")
event("g1-a", -90, "a/later.ts", "h"); event("g1-w", 4, "a/later.ts", "w", "h"); event("g1-a", 5, "a/later.ts", "w and a", "w"); live("a/later.ts", "w and a")
event("g1-a", -90, "a/held.ts", "stands"); event("g1-w", 4, "a/held.ts", "refused", "older"); live("a/held.ts", "stands")
event("g1-a", -90, "a/other.ts", "x"); event("g1-w", 4, "a/other.ts", "y", "x"); live("a/other.ts", "typed on the hub")
event("g1-a", -90, G, "program 57"); event("g1-w", 5, G, "program 58", "program 57"); live(G, "program 58")
event("g1-a", -90, "a/lost.ts", "gone from the store", keep=False); event("g1-w", 5, "a/lost.ts", "z"); live("a/lost.ts", "z")
event("g1-w", -200, "a/own-before.ts", "own old"); event("g1-w", 6, "a/own-before.ts", "own new", "own old"); live("a/own-before.ts", "own new")
event("g1-w", -10, "a/before-the-time.ts", "earlier"); live("a/before-the-time.ts", "earlier")
event("g1-a", -90, "a/twice.ts", "start"); event("g1-w", 1, "a/twice.ts", "first", "start"); event("g1-w", 7, "a/twice.ts", "second", "first"); live("a/twice.ts", "second")
event("g1-a", -90, "a/echo.ts", "good"); event("g1-w", 1, "a/echo.ts", "bad", "good"); event("g1-b", 2, "a/echo.ts", "bad", "good"); live("a/echo.ts", "bad")
event("g1-w", -300, "a/🚧️blockers/g1-w.jsonl", "one"); event("g1-w", 2, "a/🚧️blockers/g1-w.jsonl", "one two", "one"); live("a/🚧️blockers/g1-w.jsonl", "one two")
write()
expected = {"a/edit-on-head.ts": "back", "a/old-base.ts": "back", "a/no-base.ts": "back", "a/🧩️new.ts": "new", "a/deleted.ts": "back", "a/taken-away.ts": "back", "a/later.ts": "later", "a/held.ts": "same", "a/other.ts": "other", G: "guarded", "a/lost.ts": "lost", "a/own-before.ts": "back", "a/twice.ts": "back", "a/echo.ts": "back", "a/🚧️blockers/g1-w.jsonl": "own"}
before = {path: now(path) for path in expected}
code, text = run()
assert code == 0 and "nothing written" in text, text
assert {path: now(path) for path in expected} == before, "a dry run must write nothing"
assert not os.path.exists(home), "a dry run must save nothing"
event("g1-server", int((time.time() * 1000 - START) / 60000) + 1, "a/taken-away.ts", "needed")
rows = journals["g1-server"]
later = rows[:]
rows.clear()
write()
done = subprocess.Popen([sys.executable, "-I", os.path.join(HERE, "wave-back.py"), "g1-w", "2026-12-27T20:00:00", "--write", "--root", root, "--store", store, "--home", home, "--hub", "g1-server"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
while now("a/taken-away.ts") is None and done.poll() is None:
    time.sleep(0.05)
live("a/twice.ts", "somebody typed meanwhile")
rows.extend(later)
write()
text = done.communicate()[0].decode()
assert done.returncode == 1 and "'moved': 1" in text, text
saved = os.path.join(home, os.listdir(home)[0])
got = {row["path"]: row["verdict"] for row in json.load(open(saved + "/rows.json"))}
assert got == expected, {path: (got.get(path), want) for path, want in expected.items() if got.get(path) != want}
after = {"a/edit-on-head.ts": "one", "a/old-base.ts": "v2", "a/no-base.ts": "newest", "a/🧩️new.ts": "new here", "a/deleted.ts": None, "a/taken-away.ts": "needed", "a/later.ts": "w and a", "a/held.ts": "stands", "a/other.ts": "typed on the hub", G: "program 58", "a/lost.ts": "z", "a/own-before.ts": "own old", "a/twice.ts": "somebody typed meanwhile", "a/before-the-time.ts": "earlier", "a/echo.ts": "good", "a/🚧️blockers/g1-w.jsonl": "one two"}
assert {path: now(path) for path in after} == after, {path: (now(path), want) for path, want in after.items() if now(path) != want}
assert os.access(os.path.join(root, "a/no-base.ts"), os.X_OK) and not os.access(os.path.join(root, "a/old-base.ts"), os.X_OK)
assert open(saved + "/theirs/a/old-base.ts").read() == "v1 mine" and open(saved + "/before/a/old-base.ts").read() == "v2"
code, text = run()
assert code == 0 and "'back'" not in text.split("\n")[0], "a second run finds nothing to put back: " + text
shutil.rmtree(box)
print("all verdicts, writes, the moving file and the second run are right:", len(expected), "cases")
