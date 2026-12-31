#!/usr/bin/env python3
"""🚦️ would-promote.py <stage name or folder>... | --live: would the tools still be promotable with these stages on live?

Each run has a copy, a private store and a capture memo of its own, so runs do not meet. Several stages are laid over live in the order given; two that change one file are taken only when the later one was made on the text of the earlier one.

Builds a linked copy of live with the stage's text over it (every file of a promoted closure and every file beside one is a clone of its own, the rest are links, deleted files are left out), and lets the
promoter of that copy capture and stage the entries that hold a changed file into a private store: parsing, imports, computed entry sites, schema constants, named exports and the load of the candidate,
as a promotion does, with no pointer moved and every write below live refused by the kernel (`BOUNDED_NO_WRITE` of bounded.py, which books the memory): nothing below /Users, /private/tmp, /private/var/folders or /Volumes can be written, moved or removed but the folder of the run, which also is its HOME and TMPDIR. No `repo` command is started from the copy. One kernel stands for the others where it holds all their changed files; the door is taken too when it holds one.

The copy stands: it lies at one place (`/private/tmp/would-promote-standing/m`). A run first notes everything it wants, then compares it with the copy and the record beside it (kind, source, size, times, mode and inode of the source and of the entry in the copy), without a lock and without a write, and only then takes the copy lock of the machine once, lays and removes what differs, looks at each source again, and gives the lock back. The record is taken away before the first write and written after; without a valid record the copy is moved aside and laid whole. A second run at the same time, a run with less than 28 GiB free, or a place that is not this user's folder lays a fresh copy that is thrown away. `--test` checks, in temporary folders only, that a standing copy equals a fresh one.

Exit 0: captured, one line (or: nothing of it is promoted). Exit 1: the promoter refuses, with its own rows. Exit 2: anything else (doubt, trouble of this tool); never read as 0.
"""
import contextlib, fcntl, hashlib, importlib.util, json, os, random, re, resource, shutil, stat, subprocess, sys, tempfile, time, unicodedata, collections
L = "/Users/ueli/Documents/semio/"
HERE = os.path.dirname(os.path.abspath(__file__))
FIT = os.path.join(os.path.dirname(HERE), "FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS")
spec_ = importlib.util.spec_from_file_location("gentle_copy", os.path.join(FIT, "gentle-copy.py")); gentle = importlib.util.module_from_spec(spec_); spec_.loader.exec_module(gentle)
BUN = os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
CACHE = L + ".🧬semio/🦑️repo/⚡️cache/implementation"
SKIP = {".git", ".cache", ".🧬semio"}
CAPTURE = open(os.path.join(FIT, "would-promote-capture.ts"), encoding="utf8").read()
MISSING_MOST = 25
SEALED = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔣️.json"
CLOSED = ("/Users", "/private/tmp", "/private/var/folders", "/Volumes")
STANDING = "/private/tmp/would-promote-standing"
ROOM = 28 << 30
VERSION = 1

def stop(code, text):
    print(text, flush=True)
    raise SystemExit(code)

def manifests():
    """What each promoted entry read when it was last captured: its files, and the folders the capture listed or walked through (the seal receipt), which the copy must hold as folders of their own."""
    found, folders, listings = {}, set(), set()
    for name in os.listdir(CACHE):
        pointer = os.path.join(CACHE, name, "current.json")
        if not os.path.isfile(pointer): continue
        current = json.load(open(pointer))
        found[current["entry"]] = [row["path"] for row in json.load(open(os.path.join(CACHE, name, current["digest"] + ".json")))["files"]]
        walked = json.load(open(os.path.join(CACHE, name, current["digest"] + ".seal.json"))).get("tree") or {}
        folders.update(row[0] for key in ("directories", "listings") for row in walked.get(key, []))
        listings.update(row[0] for row in walked.get("listings", []))
    if not found: raise RuntimeError("no promoted manifest on this machine to lay the copy from")
    return found, folders, listings

def discard(work):
    """Removes a copy without ever following a link: its cloned folders are made writable first, as some are read-only in live."""
    for base, _, _ in os.walk(work):
        try: os.chmod(base, 0o755)
        except OSError: pass
    shutil.rmtree(work, ignore_errors=True)

LOOK = r"""
import {existsSync,readFileSync} from "node:fs";
const [live,tree,paths]=process.argv.slice(1),authorizers="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/";
const at=(path)=>existsSync(tree+path)?tree+path:live+path;
if(existsSync(tree+authorizers+"🧭️sites/🟦️.ts"))process.exit(0);
const{closureEntrySitesV1}=await import(live+authorizers+"🧭️sites/🟦️.ts");
const declared=new Map(JSON.parse(readFileSync(at(authorizers+"🧬️schema/🔣️.json"),"utf8")).$defs.ComputedEntrySites.const.map(row=>[row.owner,row.count]));
for(const path of JSON.parse(paths)){
 const found=closureEntrySitesV1(path,readFileSync(at(path),"utf8")).filter(site=>site.specifier===null);
 if(found.length>0&&declared.get(path)!==found.length)console.log("UNDECLARED "+path+":"+found[0].line+" ("+found.length+" sites, "+(declared.get(path)??0)+" declared)");
}
"""

def merged(folders, into):
    """The stages laid into one tree in the given order: each file with its last text, a file deleted by a later stage gone, one restored by a later stage back. A stage that replaces a text of an earlier one it was not made on would drop that change unseen, so it ends in doubt."""
    mine, deletes = {}, set()
    for folder in folders:
        row = json.load(open(folder + "/stage.json")); tree = folder + "/tree/"
        texts = {os.path.relpath(os.path.join(d, f), tree) for d, _, files in os.walk(tree) for f in files if not f.startswith("._")}
        gone = set(row.get("deletes", []))
        for rel in sorted((texts - gone) | gone):
            if rel in mine and row.get("bases", {}).get(rel) != mine[rel]: stop(2, f"[would-promote] DOUBT, {os.path.basename(folder)} {'deletes' if rel in gone else 'changes'} {rel}, which an earlier stage of this call changes, and was not made on that text")
        for rel in gone:
            deletes.add(rel); mine.pop(rel, None)
            if os.path.isfile(into + rel): os.remove(into + rel)
        for rel in texts - gone:
            os.makedirs(os.path.dirname(into + rel), exist_ok=True); shutil.copyfile(tree + rel, into + rel)
            mine[rel] = hashlib.sha256(open(into + rel, "rb").read()).hexdigest(); deletes.discard(rel)
        if not texts and not gone: stop(2, f"[would-promote] DOUBT, {os.path.basename(folder)} holds no file and deletes none")
    return mine, deletes

def relatives(rel, text):
    join = re.compile(r'(?:join|resolve)\(\s*import\.meta\.dir\s*,((?:\s*["\'][^"\'\n]+["\']\s*,?)+)\)'); part = re.compile(r'["\']([^"\'\n]+)["\']')
    for name in re.findall(r'["\'](\.{1,2}/[^"\'\n]*)["\']', text) + ["/".join(part.findall(m)) for m in join.findall(text)]:
        n = os.path.normpath(os.path.join(os.path.dirname(rel), name))
        if not n.startswith(".."): yield n

def reached(tree, mine, deletes, listed, listings):
    """Which changed, new and deleted files a promotion can see, and through which promoted files. The imports of live with the stages are followed from every promoted file, so a file that is new since the last promotion counts too; a new or deleted file in a folder the capture lists counts by that folder."""
    held = {path for files in listed.values() for path in files}
    above, queue = {path: set() for path in held}, collections.deque(sorted(held))
    while queue:
        rel = queue.popleft()
        if rel in deletes or not rel.endswith((".ts", ".mjs", ".cjs", ".tsx")): continue
        try: text = open(tree + rel if rel in mine else L + rel, encoding="utf8").read()
        except OSError: continue
        for n in relatives(rel, text):
            if n not in above:
                if not (n in deletes or n in mine or os.path.isfile(L + n)): continue
                above[n] = set(); queue.append(n)
            above[n].add(rel)
    found = {}
    for rel in set(mine) | deletes:
        if rel in held: found[rel] = [rel]; continue
        seen, todo, through = {rel}, [rel], set()
        while todo:
            for parent in above.get(todo.pop(), ()):
                if parent in held: through.add(parent)
                elif parent not in seen: seen.add(parent); todo.append(parent)
        if not through:
            folder = os.path.dirname(rel)
            while folder and folder not in listings: folder = os.path.dirname(folder)
            if folder and rel.endswith(".json"): through.update(path for path in held if path.startswith(folder + "/"))
        if through: found[rel] = sorted(through)[:64]
    return found, set(above)

def look(tree, mine, listed):
    """The one-second look before the capture, for the commonest fault: a computed entry site in a stage file of a promoted closure that the declarations (the stage's own when it brings them) do not name. It only ever refuses; whatever else happens, the capture decides."""
    held = {path for files in listed.values() for path in files}
    paths = sorted(p for p in mine if p in held and re.search(r"\.[cm]?[jt]sx?$", p) and not re.search(r"\.d\.[cm]?ts$", p))
    if not paths or os.environ.get("WOULD_PROMOTE_QUICK") == "0": return []
    ran = subprocess.run([BUN, "-e", LOOK, L, tree, json.dumps(paths)], capture_output=True, text=True, timeout=120, env={**os.environ, "BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0"})
    return [line[11:] for line in ran.stdout.split("\n") if line.startswith("UNDECLARED ")] if ran.returncode == 0 else []

def silence(mirror, mine):
    """No `repo` command is ever started from a copy. The load check of the door would run the declared commands (`check.commands`) through the candidate; the copy declares none, so the candidate is only loaded."""
    path = os.path.join(mirror, SEALED)
    if os.path.islink(path) or os.path.realpath(path) != os.path.join(os.path.realpath(mirror), SEALED): raise RuntimeError("the sealed policy of the copy is not a file of its own")
    policy = json.load(open(path, encoding="utf8"))
    if not isinstance(policy["check"]["commands"], list): raise RuntimeError("the sealed policy no longer declares its check commands as a list")
    policy["check"]["commands"] = []
    text = json.dumps(policy, ensure_ascii=False, indent=2)
    if open(path, encoding="utf8").read() != text:
        open(path + ".new", "w", encoding="utf8").write(text); os.replace(path + ".new", path)
    if SEALED in mine: mine[SEALED] = hashlib.sha256(text.encode()).hexdigest()

def discovered(tree, mine, deletes, real):
    """What the capture walks for the code it holds, whatever kernel: the `🧬️schema` folder beside every code file, with everything below, and every `.json` a file names by a relative path (the discovery of the authorizer). Adds the named files to `real` and answers the schema folders."""
    found, bases = set(), [L] + ([tree] if tree else [])
    named = re.compile(r'(["\'`])(\.{1,2}/[^"\'`\\\r\n$]+\.json)\1')
    for rel in sorted(real):
        if not re.search(r"\.[cm]?[jt]sx?$", rel): continue
        source = tree + rel if rel in mine else L + rel
        if not os.path.isfile(source): continue
        beside = os.path.join(os.path.dirname(rel), "🧬️schema")
        for base in bases:
            if os.path.isdir(base + beside): found.update(os.path.relpath(a, base) for a, _, _ in os.walk(base + beside))
        for match in named.finditer(open(source, encoding="utf8", errors="replace").read()):
            child = os.path.normpath(os.path.join(os.path.dirname(rel), match[2]))
            if child.startswith("..") or set(child.split("/")) & {"node_modules", ".cache"} or child in deletes: continue
            if os.path.isfile(tree + child if child in mine else L + child): real.add(child)
    return found

def fold(name):
    """🔡️ The name as the volume tells entries apart: macOS keeps the spelling and compares without case and composition."""
    return unicodedata.normalize("NFD", name).casefold() if sys.platform == "darwin" else name

def signature(row):
    """✍️ What of a regular file changes when anybody writes it, replaces it or changes its rights."""
    return [row.st_size, row.st_mtime_ns, row.st_ctime_ns, row.st_mode, row.st_ino]

def state(path, row):
    """🔎️ An entry of the copy as the record holds it."""
    if stat.S_ISLNK(row.st_mode): return ["l", os.readlink(path), row.st_mode]
    return ["f", *signature(row)] if stat.S_ISREG(row.st_mode) else ["d"]

class Standing:
    """🗿️ The `lay` of a copy that stays, in two steps: the calls of `build` only note what is wanted and `plan` compares it with the copy and the record, neither writes; `apply` lays and removes what differs. A folder of the copy is only entered when it is a folder and no link, and nothing is followed."""
    def __init__(self, out, record, staged=""):
        rows = None
        try:
            held = json.load(open(record, encoding="utf8"))
            if (held["version"], held["out"]) == (VERSION, out) and stat.S_ISDIR(os.lstat(out).st_mode): rows = held["entries"]
        except (OSError, ValueError, KeyError, TypeError): pass
        mask = os.umask(0); os.umask(mask)
        self.out, self.record, self.staged, self.new, self.old, self.default = out, record, staged, rows is None, rows or {}, 0o777 & ~mask
        self.want, self.src, self.dirs, self.names, self.roots, self.now = {}, {}, {}, {}, {}, {}
        self.turnable, self.rule, self.after = set(), None, None
        self.removals, self.makes, self.trees, self.lays, self.fix = [], [], [], [], set()
        self.laid = self.removed = 0
        self.removing = 0.0
    def path(self, rel):
        return os.path.join(self.out, rel) if rel else self.out
    def rel(self, path):
        path = path.rstrip("/")
        if path == self.out: return ""
        rel = path[len(self.out) + 1:]
        if not path.startswith(self.out + "/") or {"", ".", ".."} & set(rel.split("/")): raise RuntimeError("not a place in the copy: " + path)
        return rel
    def claim(self, folder, name):
        return self.names.setdefault(folder, {}).setdefault(fold(name), name)
    def children(self, folder):
        return [os.path.join(folder, name) for name in self.names.get(folder, {}).values()]
    def dir(self, rel):
        if rel in self.dirs: return rel
        if rel:
            head, name = os.path.split(rel); head = self.dir(head); rel = os.path.join(head, self.claim(head, name))
        self.dirs.setdefault(rel, self.default)
        return rel
    def place(self, path):
        head, name = os.path.split(self.rel(path)); head = self.dir(head)
        return os.path.join(head, self.claim(head, name))
    def sign(self, a, row):
        """✍️ A file of the stage is laid into the run folder anew each time, so it counts by its text."""
        if self.staged and a.startswith(self.staged): return ["f", "stage:" + a[len(self.staged):], [hashlib.sha256(open(a, "rb").read()).hexdigest(), row.st_mode]]
        return ["f", a, signature(row)]
    def folder(self, path):
        self.dir(self.rel(path))
    def link(self, target, path):
        rel = self.place(path); self.want[rel] = ["l", target, None]; self.src.pop(rel, None)
    def file(self, a, b):
        rel = self.place(b); self.want[rel] = self.sign(a, os.stat(a)); self.src[rel] = (a, False)
    def tree(self, a, b):
        self.note(a, self.place(b))
    def note(self, a, rel):
        """📝️ A whole folder of the source as it is now; an entry that is removed meanwhile is left out."""
        try:
            row = os.lstat(a)
            if stat.S_ISLNK(row.st_mode): self.want[rel] = ["l", os.readlink(a), None]
            elif stat.S_ISREG(row.st_mode): self.want[rel] = self.sign(a, row)
            elif stat.S_ISDIR(row.st_mode):
                names = os.listdir(a); self.dirs[rel] = stat.S_IMODE(row.st_mode); self.roots[rel] = a
                for name in names: self.note(os.path.join(a, name), os.path.join(rel, self.claim(rel, name)))
                return
            else: return
            self.src[rel] = (a, True)
        except FileNotFoundError:
            if os.path.lexists(a): raise
    def turned(self, target):
        prefix = self.rule
        return self.out + "/" + target[len(prefix):] if prefix and target.startswith(prefix) else target
    def turn(self, top, prefix):
        """🔁️ The turning of `store`, on what is wanted: the links of the tree and of its `@` folders that name the checkout name the copy, and their folder gets 755."""
        self.rule = prefix
        folders = [self.rel(top)]
        while folders:
            folder = folders.pop()
            for rel in self.children(folder):
                row = self.want.get(rel)
                if row and row[0] == "l":
                    self.turnable.add(rel)
                    if row[1].startswith(prefix): self.want[rel] = ["l", self.turned(row[1]), None]; self.dirs[folder] = 0o755
                elif rel in self.dirs and os.path.basename(rel).startswith("@"): folders.append(rel)
    def plan(self):
        """🧭️ What has to be removed, made and laid, read from the copy and the record; writes nothing."""
        if self.new: self.missing("")
        else: self.look("")
    def missing(self, rel):
        if rel in self.roots: self.trees.append(rel)
        elif rel in self.dirs:
            self.makes.append(rel)
            for child in self.children(rel): self.missing(child)
        elif rel in self.want: self.lays.append(rel)
    def look(self, folder):
        if stat.S_IMODE(os.lstat(self.path(folder)).st_mode) != self.dirs[folder]: self.fix.add(folder)
        with os.scandir(self.path(folder)) as rows: there = {row.name: row for row in rows}
        wanted = self.names.get(folder, {}).values()
        for name, row in there.items():
            if name not in wanted: self.removals.append(os.path.join(folder, name))
        for name in wanted:
            rel = os.path.join(folder, name); row = there.get(name)
            if rel in self.dirs:
                if row is not None and row.is_dir(follow_symlinks=False): self.look(rel); continue
            elif rel in self.want:
                old = self.old.get(rel)
                if row is not None and old and old[:3] == self.want[rel] and old[3] == state(row.path, row.stat(follow_symlinks=False)): self.now[rel] = old; continue
            if row is not None: self.removals.append(rel)
            self.missing(rel)
    def changes(self):
        return bool(self.removals or self.makes or self.trees or self.lays)
    def open(self, folder):
        mode = os.lstat(self.path(folder)).st_mode
        if mode & 0o700 != 0o700: os.chmod(self.path(folder), stat.S_IMODE(mode) | 0o700); self.fix.add(folder)
    def remove(self, path, lay, count=True):
        row = os.lstat(path); lay.step()
        if stat.S_ISDIR(row.st_mode):
            if row.st_uid != os.getuid(): raise RuntimeError("a folder of the copy that is not this user's: " + path)
            if row.st_mode & 0o700 != 0o700: os.chmod(path, stat.S_IMODE(row.st_mode) | 0o700)
            for name in os.listdir(path): self.remove(os.path.join(path, name), lay, count)
            os.rmdir(path)
        else: os.unlink(path)
        self.removed += count
    def again(self, rel):
        """🔂️ What is wanted at this place by the source as it is now."""
        if rel not in self.src: return self.want[rel]
        a, soft = self.src[rel]
        row = os.lstat(a) if soft else os.stat(a)
        if soft and stat.S_ISLNK(row.st_mode): return ["l", self.turned(os.readlink(a)) if rel in self.turnable else os.readlink(a), None]
        if stat.S_ISREG(row.st_mode): return self.sign(a, row)
        raise FileNotFoundError(a)
    def put(self, rel, lay):
        """📌️ Lays one entry and looks at its source right after: changed meanwhile, it is laid again, at most three times."""
        path = self.path(rel); self.open(os.path.dirname(rel))
        for _ in range(3):
            if os.path.lexists(path): self.remove(path, lay, False)
            row = self.want[rel]
            try:
                if row[0] == "l": lay.link(row[1], path)
                else: lay.file(self.src[rel][0], path)
                now = self.again(rel)
            except (FileNotFoundError, NotADirectoryError):
                if not self.src.get(rel, (None, False))[1]: raise
                if os.path.lexists(path): self.remove(path, lay, False)
                return
            if now == row: self.now[rel] = [*row, state(path, os.lstat(path))]; self.laid += 1; return
            self.want[rel] = now
        raise RuntimeError("DOUBT, the source keeps changing while it is laid: " + rel)
    def settle(self, folder, lay):
        """⚖️ After a whole folder was laid in one go: every entry of it is held against what is wanted and against its source."""
        self.fix.add(folder); self.open(folder)
        wanted = self.names.get(folder, {}).values()
        for name in os.listdir(self.path(folder)):
            if name not in wanted: self.remove(os.path.join(self.path(folder), name), lay, False)
        for rel in self.children(folder):
            path = self.path(rel)
            if rel in self.dirs:
                if os.path.islink(path) or not os.path.isdir(path):
                    if os.path.lexists(path): self.remove(path, lay, False)
                    lay.folder(path)
                self.laid += 1
                self.settle(rel, lay)
            elif rel in self.want:
                row = self.want[rel]
                try: found = os.lstat(path); good = (os.readlink(path) == row[1] if stat.S_ISLNK(found.st_mode) else False) if row[0] == "l" else stat.S_ISREG(found.st_mode)
                except FileNotFoundError: good = False
                try: good = good and self.again(rel) == row
                except (FileNotFoundError, NotADirectoryError): good = False
                if good: self.now[rel] = [*row, state(path, found)]; self.laid += 1
                else: self.put(rel, lay)
    def apply(self, lay):
        """🏗️ Carries the plan out; `lay` is None when only the rights of folders differ."""
        with contextlib.suppress(FileNotFoundError): os.unlink(self.record)
        if self.new and os.path.lexists(self.out): os.rename(self.out, f"{os.path.dirname(self.out)}/.gone-{time.time_ns()}")
        began = time.monotonic()
        for rel in self.removals: self.open(os.path.dirname(rel)); self.remove(self.path(rel), lay)
        self.removing = time.monotonic() - began
        for rel in self.makes:
            if rel: self.open(os.path.dirname(rel)); self.laid += 1
            lay.folder(self.path(rel)); self.fix.add(rel)
        for rel in self.trees:
            self.open(os.path.dirname(rel)); lay.tree(self.roots[rel], self.path(rel)); self.laid += 1; self.settle(rel, lay)
        for rel in self.lays: self.put(rel, lay)
        for rel in sorted(self.fix, key=len, reverse=True):
            with contextlib.suppress(FileNotFoundError):
                row = os.lstat(self.path(rel))
                if stat.S_ISDIR(row.st_mode) and stat.S_IMODE(row.st_mode) != self.dirs[rel]: os.chmod(self.path(rel), self.dirs[rel])
    def seal(self, again=()):
        """🔏️ Notes how every named entry looks after the steps that change the copy, and writes the record."""
        for rel in again:
            if rel in self.now: self.now[rel] = [*self.now[rel][:3], state(self.path(rel), os.lstat(self.path(rel)))]
        with open(self.record + ".part", "w", encoding="utf8") as part: part.write(json.dumps({"version": VERSION, "out": self.out, "entries": self.now}, ensure_ascii=False))
        os.replace(self.record + ".part", self.record)

def taken(base):
    """🔒️ The lock of the standing copy, held as long as the run or a child that got it lives; None when this run lays a fresh copy."""
    if shutil.disk_usage(os.path.dirname(base)).free < ROOM: return None
    with contextlib.suppress(FileExistsError): os.mkdir(base, 0o700)
    row = os.lstat(base)
    if not stat.S_ISDIR(row.st_mode) or row.st_uid != os.getuid(): return None
    lock = os.open(base + "/lock", os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW, 0o600)
    try: fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError: os.close(lock); return None
    return lock

def sweep(base):
    """🗑️ Throws away the copies that were moved aside."""
    for name in os.listdir(base):
        if not name.startswith(".gone-"): continue
        path = os.path.join(base, name)
        if os.path.isdir(path) and not os.path.islink(path): discard(path)
        else: os.unlink(path)

def copied(work, base, lock, laying, tree, deletes, mine, listed, walked):
    """🪞️ The copy of this run, built and silenced: the standing one when its lock is held, else a fresh one below the run folder. Answers its place and what was done."""
    if lock is None:
        mirror = work + "/m"
        with laying() as lay: build(lay, mirror, tree, deletes, mine, listed, walked)
        silence(mirror, mine)
        return mirror, "new, thrown away after the run"
    mirror = base + "/m"
    began = time.monotonic()
    lay = Standing(mirror, base + "/record.json", tree)
    build(lay, mirror, tree, deletes, mine, listed, walked)
    lay.plan()
    checked, waited, laid, rests = time.monotonic() - began, 0.0, 0.0, 0.0
    applied = lay.changes() or bool(lay.fix)
    if lay.changes():
        asked = time.monotonic()
        with laying() as real:
            begun = time.monotonic(); waited = begun - asked
            lay.apply(real)
            laid, rests = time.monotonic() - begun - lay.removing, real.waited
    elif applied: lay.apply(None)
    silence(mirror, mine)
    lay.after()
    if applied: lay.seal([SEALED])
    return mirror, f"standing copy {'new' if lay.new else 'brought up to date'}, {lay.laid} entries laid, {lay.removed} removed; checked {checked:.0f} s, waited {waited:.0f} s for the copy line, laid {laid:.0f} s (of which rests {rests:.0f} s), removed {lay.removing:.0f} s"

def build(lay, out, tree, deletes, mine, listed, walked):
    source = lambda rel: tree + rel if rel in mine else L + rel
    join = re.compile(r'(?:join|resolve)\(\s*import\.meta\.dir\s*,((?:\s*["\'][^"\'\n]+["\']\s*,?)+)\)'); part = re.compile(r'["\']([^"\'\n]+)["\']')
    real = set(listed) | set(mine) | {"package.json", "📋️project.json"}
    queue = collections.deque(sorted(mine))
    while queue:
        rel = queue.popleft()
        if not rel.endswith((".ts", ".mjs", ".cjs", ".tsx")): continue
        text = open(source(rel), encoding="utf8").read()
        for name in re.findall(r'["\'](\.{1,2}/[^"\'\n]+)["\']', text) + ["/".join(part.findall(m)) for m in join.findall(text)]:
            n = os.path.normpath(os.path.join(os.path.dirname(rel), name))
            if n not in real and not n.startswith("..") and n not in deletes and os.path.isfile(source(n)): real.add(n); queue.append(n)
    real -= deletes
    walks = discovered(tree, mine, deletes, real)
    packages = set()
    for base, names, files in os.walk(L + "node_modules"):
        for n in names + files:
            entry = os.path.join(base, n)
            if os.path.islink(entry):
                target = os.path.normpath(os.path.join(base, os.readlink(entry)))
                if target.startswith(L) and "node_modules" not in target[len(L):].split("/") and os.path.isfile(target + "/package.json"): packages.add(target[len(L):])
        names[:] = [n for n in names if n.startswith("@")]
    real |= {package + "/package.json" for package in packages} - deletes
    folders = {""}
    for rel in real | deletes | {folder + "/." for folder in walked | walks if folder and (os.path.isdir(L + folder) or folder in walks) and not set(folder.split("/")) & (SKIP | {"node_modules"})}:
        d = os.path.dirname(rel)
        while d not in folders: folders.add(d); d = os.path.dirname(d)
    def link(r, o):
        """A link of the copy that never leads back into live by itself: a link of live keeps its own target (one into the checkout is turned into the copy), anything else points at live."""
        if not os.path.islink(L + r): return lay.link(L + r, o)
        target = os.readlink(L + r)
        lay.link(out + "/" + target[len(L):] if target.startswith(L) else target, o)
    def store():
        """The installed packages, as live holds them: `node_modules` is a link to a folder of the checkout, which is laid whole, file by file (its own links kept), and every link in it that names the checkout is turned into the copy, so a package of the workspace resolves inside the copy."""
        target = os.path.realpath(L + "node_modules")
        if not target.startswith(L): raise RuntimeError("node_modules of live does not lie in the checkout: " + target)
        kept = os.path.join(out, target[len(L):])
        lay.folder(os.path.dirname(kept))
        lay.tree(target, kept)
        if os.path.islink(L + "node_modules"): lay.link(kept, os.path.join(out, "node_modules"))
        if isinstance(lay, Standing): return lay.turn(kept, L)
        for base, names, files in os.walk(kept):
            for n in names + files:
                entry = os.path.join(base, n)
                if os.path.islink(entry) and os.readlink(entry).startswith(L):
                    named = out + "/" + os.readlink(entry)[len(L):]
                    os.chmod(base, 0o755); os.remove(entry); os.symlink(named, entry)
            names[:] = [n for n in names if n.startswith("@") and not os.path.islink(os.path.join(base, n))]
    for d in sorted(folders, key=len):
        lay.folder(os.path.join(out, d))
        names = set(os.listdir(L + d)) if os.path.isdir(L + d) else set()
        for n in names | {os.path.basename(r) for r in mine if os.path.dirname(r) == d}:
            r = os.path.join(d, n)
            if r in folders or r in deletes or (d == "" and n in SKIP) or n.startswith("._"): continue
            o = os.path.join(out, r); s = source(r)
            if d == "" and n == "node_modules": continue
            elif os.path.isfile(s) and (r in real or d):
                lay.file(s, o)
            else: link(r, o)
    store()
    def whole():
        for folder in walks:
            for base, names, files in os.walk(os.path.join(out, folder)):
                for n in names + files:
                    if os.path.islink(os.path.join(base, n)) and n != "node_modules": raise RuntimeError("the copy only links " + os.path.relpath(os.path.join(base, n), out) + ", which the capture walks")
            if os.path.isdir(L + folder) and os.path.islink(os.path.join(out, folder)): raise RuntimeError("the copy only links " + folder + ", which the capture walks")
    if isinstance(lay, Standing): lay.after = whole
    else: whole()

def main():
    if len(sys.argv) < 2 or ("--live" in sys.argv and len(sys.argv) != 2): stop(2, "usage: would-promote.py <stage name or folder>... | --live")
    started = time.monotonic()
    folders = [] if sys.argv[1] == "--live" else [(n if os.sep in n else os.path.expanduser("~/.local/share/semio/" + n)).rstrip("/") for n in sys.argv[1:]]
    name = " + ".join(os.path.basename(f) for f in folders) or "live, untouched"
    work = tempfile.mkdtemp(prefix="wp", dir="/private/tmp")
    locks = []
    try:
        judge(folders, name, work, started, locks)
    finally:
        discard(work)
        forget(work + "/m")
        if locks and locks[0] is not None:
            forget(STANDING + "/m"); sweep(STANDING); os.close(locks[0])

def forget(mirror):
    """🧽️ Discards the capture memo of the copy at this path."""
    shutil.rmtree(os.path.expanduser("~/Library/Caches/semio-repo/source-memo/") + hashlib.sha256(mirror.encode()).hexdigest()[:20], ignore_errors=True)

def judge(folders, name, work, started, locks):
    tree, mine, deletes = "", {}, set()
    if folders:
        tree = work + "/t/"; os.makedirs(tree)
        mine, deletes = merged(folders, tree)
    listed, walked, listings = manifests()
    touched, reachable = reached(tree, mine, deletes, listed, listings)
    if folders and not touched: stop(0, f"[would-promote] {name}: nothing of it is promoted ({len(mine)} changed or new files and {len(deletes)} deleted, none reached from a promoted file; {time.monotonic() - started:.0f} s)")
    early = look(tree, mine, listed) if mine else []
    if early: stop(1, f"[would-promote] {name}: REFUSED, no machine could promote its tools (first look, {time.monotonic() - started:.0f} s; the sealed promotion refuses a computed entry site that ComputedEntrySites does not declare)\n" + "\n".join("  " + row for row in early[:8]))
    store = work + "/s"
    os.makedirs(store)
    below = {os.path.relpath(a, L) + "/." for folder in listings if folder and os.path.isdir(L + folder) for a, names, _ in os.walk(L + folder) if not set(os.path.relpath(a, L).split("/")) & (SKIP | {"node_modules", "target"})}
    locks.append(taken(STANDING))
    if locks[0] is not None: forget(STANDING + "/m")
    mirror, how = copied(work, STANDING, locks[0], gentle.laying, tree, deletes, mine, {path for files in listed.values() for path in files} | {path for path in reachable if os.path.isfile((tree if path in mine else L) + path)}, walked | {folder[:-2] for folder in below})
    built = time.monotonic() - started
    own = {name: work + "/own/" + folder for name, folder in (("HOME", "home"), ("TMPDIR", "tmp"), ("XDG_CACHE_HOME", "cache"), ("XDG_STATE_HOME", "state"), ("XDG_CONFIG_HOME", "config"))}
    for folder in own.values(): os.makedirs(folder)
    ask, verdict = work + "/ask.json", work + "/verdict.json"
    json.dump({"stage": {**mine, **{path: "deleted" for path in deletes}}, "manifests": listed, "through": touched}, open(ask, "w"))
    environment = {key: value for key, value in os.environ.items() if not key.startswith(("SEMIO_SEALED", "SEMIO_WORKSPACE", "SEMIO_SOURCE"))}
    environment.update(BUN_RUNTIME_TRANSPILER_CACHE_PATH="0", SEMIO_REPO_CHANGES="off", BOUNDED_NO_WRITE=":".join(path for path in CLOSED if os.path.isdir(path)), BOUNDED_WRITE_STILL=work if locks[0] is None else work + ":" + mirror)
    bounded = [sys.executable, "-I", os.path.join(HERE, "..", "FAST-LANDINGS-AND-TESTS", "bounded.py"), "--memory=" + os.environ.get("WOULD_PROMOTE_MEMORY", "1536"), "--minutes=" + os.environ.get("WOULD_PROMOTE_MINUTES", "30"), "--"]
    open(mirror + "/would-promote-capture.ts", "w", encoding="utf8").write(CAPTURE)
    ran = subprocess.run(bounded + ["/usr/bin/env", *(f"{key}={value}" for key, value in own.items()), BUN, mirror + "/would-promote-capture.ts", mirror, store, verdict, ask], cwd=mirror, env=environment, capture_output=True, text=True, pass_fds=[lock for lock in locks if lock is not None])
    log = ran.stdout + ran.stderr
    peak = re.findall(r"\[bounded\] exit \d+, peak (\d+ MB)", log)
    cost = f"copy {built:.0f} s ({how}), together {time.monotonic() - started:.0f} s, peak {peak[-1] if peak else 'unknown'}"
    shown = lambda text: text.replace(mirror + "/", "").replace(work, "")
    try: answer = json.load(open(verdict))
    except (OSError, ValueError): stop(2, f"[would-promote] {name}: DOUBT, the capture wrote no verdict (exit {ran.returncode}; {cost})\n" + shown(log[-1500:]))
    if answer["state"] == "refused":
        stop(1, f"[would-promote] {name}: REFUSED, no machine could promote its tools ({cost})\n" + "\n".join(shown(f"  {r['entry']}: {r['path']}: {r['message']}") for r in answer["rows"][:8]))
    if answer["state"] != "ok" or ran.returncode != 0 or not answer["entries"]:
        stop(2, f"[would-promote] {name}: DOUBT, {shown(answer['why'] or 'the run ended with ' + str(ran.returncode))} ({cost})\n" + shown(log[-1500:]))
    for e in answer["entries"]:
        gone = [p for p in e["lacking"] if p not in deletes and os.path.isfile(tree + p if p in mine else L + p)]
        if len(gone) > MISSING_MOST: stop(2, f"[would-promote] {name}: DOUBT, the capture of {e['entry']} lacks {len(gone)} files that the promoted manifest holds and that exist, first {', '.join(p.split('modules/', 1)[-1] for p in gone[:6])} ({cost})")
    kernels = ", ".join(f"{e['entry']} {e['files']} files" for e in answer["entries"])
    stop(0, f"[would-promote] {name}: promotable; captured {kernels}; {answer['covered']} of {len(mine)} stage files are in these closures ({cost})")

class Plain(gentle.Lay):
    """🧸️ The laying of the machine without its lock and waits, for small temporary trees."""
    waited = 0.0
    def __init__(self): self.count = 0
    def step(self, entries=1): self.count += entries
    def below(self, path, room): return None

def seen(root, out=None):
    """🔬️ Every entry of a tree with kind, mode and text or link target; the place of the copy reads as OUT."""
    found = {}
    for base, names, files in os.walk(root):
        for name in names + files:
            path = os.path.join(base, name); row = os.lstat(path); rel = os.path.relpath(path, root)
            if stat.S_ISLNK(row.st_mode): found[rel] = ("link", row.st_mode, os.readlink(path).replace(out or root, "OUT"))
            elif stat.S_ISDIR(row.st_mode): found[rel] = ("folder", row.st_mode)
            else: found[rel] = ("file", row.st_mode, open(path, "rb").read())
    return found

class Box:
    """🧰️ A small live tree, the stages beside it and the place of a standing copy, all in one temporary folder."""
    def __init__(self, root):
        global L
        self.root, self.live, self.base, self.runs = root, root + "/live", root + "/standing", 0
        L = self.live + "/"
        self.lock = taken(self.base)
        assert self.lock is not None, "no room or no lock"
        for rel, text in (("package.json", "{}"), ("📋️project.json", "{}"), ("README.md", "read me"), (SEALED, json.dumps({"check": {"commands": ["repo x"]}})), ("a/one.ts", 'import "./two.ts"; import "../b/c/three.ts"'), ("a/two.ts", "2"), ("a/data.json", "{}"), ("a/🧬️schema/s.json", "{}"), ("a/deep/er/x.txt", "x"), ("b/c/three.ts", "3"), ("b/other.txt", "o"), ("far/y.txt", "y"),
                          (".cache/b/nm/pkg/index.js", "p"), (".cache/b/nm/pkg/lib/m.js", "m"), (".cache/b/nm/@s/plain/i.js", "i"), (".cache/b/nm/@ro/f", "f")): self.write(rel, text)
        for rel, target in (("alias", "a"), ("whole", L + "b/other.txt"), ("a/lk", "two.ts"), ("a/into", L + "b/c/three.ts"), (".cache/b/nm/@s/b", L + "b"), (".cache/b/nm/@ro/a", L + "a"), (".cache/b/nm/.bin/p", "../pkg/index.js"), ("node_modules", L + ".cache/b/nm")): self.link(rel, target)
        os.chmod(self.live + "/.cache/b/nm/@ro", 0o555)
    def clear(self, rel):
        path, at = os.path.join(self.live, rel), self.live
        for part in rel.split("/")[:-1]:
            at = os.path.join(at, part)
            if os.path.islink(at) or os.path.isfile(at): os.remove(at)
            if os.path.isdir(at): os.chmod(at, 0o755)
        if os.path.isdir(path) and not os.path.islink(path): discard(path)
        elif os.path.lexists(path): os.remove(path)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        return path
    def write(self, rel, text, root=None):
        if root is None: path = self.clear(rel)
        else: path = os.path.join(root, rel); os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf8") as out: out.write(text)
    def link(self, rel, target):
        os.symlink(target, self.clear(rel))
    def stage(self, name, files, deletes=()):
        folder = self.root + "/" + name
        shutil.rmtree(folder, ignore_errors=True)
        for rel, text in files.items(): self.write(rel, text, folder + "/tree")
        os.makedirs(folder + "/tree", exist_ok=True)
        with open(folder + "/stage.json", "w", encoding="utf8") as out: json.dump({"deletes": list(deletes)}, out)
        return folder
    def run(self, stage=None, lock="own", laying=None):
        """🏃️ One run the standing way and one the old way into a fresh folder, compared entry for entry; live is as before."""
        self.runs += 1
        found = []
        for held in (self.lock if lock == "own" else lock, None):
            work = f"{self.root}/w{self.runs}-{len(found)}"; os.makedirs(work + "/t")
            tree, mine, deletes = "", {}, set()
            if stage: tree = work + "/t/"; mine, deletes = merged([stage], tree)
            before = seen(self.live)
            said = []
            take = laying if laying and held is not None else lambda: contextlib.nullcontext(said.append("take") or Plain())
            mirror, how = copied(work, self.base, held, take, tree, deletes, mine, {"a/one.ts", SEALED}, {"b/c", "a"})
            if laying and held is not None: before = seen(self.live)
            assert seen(self.live) == before, "live was written to"
            found.append((seen(mirror), how, mirror, said))
            if held is None: fresh = found[-1][0]
        standing, how, mirror, said = found[0]
        differ = sorted(rel for rel in set(standing) | set(fresh) if standing.get(rel) != fresh.get(rel))
        assert not differ, (self.runs, how, [(rel, standing.get(rel), fresh.get(rel)) for rel in differ[:6]])
        numbers = re.findall(r"(\d+) entries laid, (\d+) removed", how)
        self.how, self.took = how, len(said)
        for n in os.listdir(self.root):
            if n.startswith(f"w{self.runs}-"): discard(os.path.join(self.root, n))
        return (int(numbers[0][0]), int(numbers[0][1])) if numbers else None
    def at(self, rel):
        return os.path.join(self.base, "m", rel)

def between(box):
    """⏳️ What happens around the one moment the copy lock is taken."""
    said, real = [], Standing.plan
    def planned(self): real(self); said.append("checked")
    @contextlib.contextmanager
    def counted():
        said.append("take")
        try: yield Plain()
        finally: said.append("give")
    Standing.plan = planned
    try:
        assert box.run(laying=counted) == (0, 0) and said == ["checked"], ("an empty plan takes no lock", said)
        said.clear(); box.write("a/two.ts", "once"); box.write(".cache/b/nm/pkg-new/y.js", "y"); box.run(laying=counted)
        assert said == ["checked", "take", "give"], ("the lock is taken once, after the last check", said)
    finally: Standing.plan = real
    def then(act):
        @contextlib.contextmanager
        def laying(): act(); yield Plain()
        return laying
    def several():
        box.write("a/two.ts", "changed between check and laying"); box.write(".cache/b/nm/@s/plain/i.js", "also"); box.write("a/data.json", '{"later":1}')
        box.clear(".cache/b/nm/@s/plain/gone.js")
    box.write("a/two.ts", "noted"); box.write(".cache/b/nm/@s/plain/gone.js", "g"); box.write(".cache/b/nm/@s/plain/i.js", "i2"); box.write("a/data.json", "{ }")
    box.run(laying=then(several)); assert open(box.at("a/two.ts")).read() == "changed between check and laying" and not os.path.lexists(box.at(".cache/b/nm/@s/plain/gone.js"))
    assert box.run() == (0, 0), box.how
    os.remove(box.base + "/record.json"); box.run(laying=then(lambda: (box.write("a/two.ts", "during the first laying"), box.write(".cache/b/nm/pkg-new/y.js", "yy"), os.remove(box.live + "/.cache/b/nm/@s/b"), os.symlink(L + "a", box.live + "/.cache/b/nm/@s/b"))))
    assert box.run() == (0, 0), box.how
    sweep(box.base)
    print("passes: an empty plan takes no lock, a plan takes it once and after the last check, a source that changes between check and laying is laid as it then is")
    class Restless(Plain):
        def file(self, a, b):
            super().file(a, b)
            if a.endswith("a/two.ts"): box.write("a/two.ts", f"again {self.count}")
    work = box.root + "/restless"; os.makedirs(work)
    run = lambda lay: copied(work, box.base, box.lock, lambda: contextlib.nullcontext(lay), "", set(), {}, {"a/one.ts", SEALED}, {"b/c", "a"})
    box.write("a/two.ts", "restless")
    try: run(Restless())
    except RuntimeError as error: assert "keeps changing" in str(error), error
    else: raise AssertionError("a source that never rests must end in doubt")
    assert not os.path.exists(box.base + "/record.json") and box.run()[0] > 20
    print("passes: a source that changes again and again ends in doubt after three times")
    sweep(box.base)
    class Cut(Plain):
        def file(self, a, b):
            if self.count > 1: raise KeyboardInterrupt
            super().file(a, b)
    def cut():
        raise KeyboardInterrupt
    for base, _, names in os.walk(box.at("a")):
        for n in names: os.remove(os.path.join(base, n))
    before, record = seen(box.base + "/m"), open(box.base + "/record.json", "rb").read()
    try: copied(work, box.base, box.lock, then(cut), "", set(), {}, {"a/one.ts", SEALED}, {"b/c", "a"})
    except KeyboardInterrupt: pass
    else: raise AssertionError("the run was not cut off")
    assert seen(box.base + "/m") == before and open(box.base + "/record.json", "rb").read() == record
    assert box.run()[0] > 0 and "brought up to date" in box.how
    for base, _, names in os.walk(box.at("a")):
        for n in names: os.remove(os.path.join(base, n))
    try: run(Cut())
    except KeyboardInterrupt: pass
    else: raise AssertionError("the run was not cut off")
    assert not os.path.exists(box.base + "/record.json") and box.run()[0] > 20 and "standing copy new" in box.how
    sweep(box.base)

def handed(box):
    """🤲️ The fallback when little room is free, and the lock that lives on in a child."""
    real = shutil.disk_usage
    try:
        for free, held in (((28 << 30) - 1, False), (28 << 30, True)):
            shutil.disk_usage = lambda path: collections.namedtuple("Usage", "total used free")(1 << 40, 0, free)
            globals()["ROOM"] = 28 << 30
            os.close(box.lock); box.lock = taken(box.base); assert (box.lock is not None) is held, (free, box.lock)
            if not held:
                assert box.run(lock=box.lock) is None and "thrown away" in box.how
                globals()["ROOM"] = 1 << 20; box.lock = taken(box.base)
    finally: shutil.disk_usage = real; globals()["ROOM"] = 1 << 20
    print("passes: with less than 28 GiB free (a made-up figure) no standing copy is taken and a fresh one is laid; with 28 GiB it is")
    child = subprocess.Popen([sys.executable, "-I", "-c", "import sys; print('up', flush=True); sys.stdin.read()"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, pass_fds=[box.lock])
    assert child.stdout.readline() == b"up\n"; os.close(box.lock)
    assert taken(box.base) is None, "the child must hold the lock"
    child.communicate(); box.lock = taken(box.base); assert box.lock is not None
    print("passes: the lock handed to a child is held until the child ends")

def cases(box):
    """📋️ The named cases."""
    laid, _ = box.run(); assert laid > 20 and "standing copy new" in box.how, box.how
    assert box.run() == (0, 0) and box.took == 0 and "brought up to date" in box.how, ("second run", box.how, box.took)
    assert os.readlink(box.at(".cache/b/nm/@s/b")) == box.base + "/m/b" and stat.S_IMODE(os.lstat(box.at(".cache/b/nm/@ro")).st_mode) == 0o755
    print("passes: a second run with nothing changed lays 0, removes 0 and never takes the copy lock; turned links stay turned")
    box.write("a/two.ts", "22"); got = box.run(); assert got == (2, 2), ("the file and the link to it", got)
    box.write(".cache/b/nm/pkg/lib/m.js", "mm"); assert box.run() == (1, 1)
    box.write("a/new.ts", "n"); box.write("a/fresh/deep/n.txt", "n"); box.write(".cache/b/nm/added/x/y.js", "y"); assert box.run()[1] == 0
    for rel in ("a/new.ts", "a/fresh", ".cache/b/nm/added"): box.clear(rel)
    got = box.run(); assert got == (0, 5), got
    os.chmod(box.live + "/b/other.txt", 0o755); os.chmod(box.live + "/.cache/b/nm/pkg/index.js", 0o755); box.run()
    print("passes: changed, new, deleted and re-moded files on live, inside and outside node_modules")
    for rel in ("a/two.ts", "b/other.txt", ".cache/b/nm/pkg/index.js", "far"):
        box.write(rel + "/inner.txt", "i"); box.run(); box.write(rel, "file again"); box.run()
    print("passes: a file that becomes a folder and the reverse")
    for rel in ("a/two.ts", "a/lk", "README.md", "alias", ".cache/b/nm/.bin/p", ".cache/b/nm/pkg"):
        for turn in (("write", "link", "write") if os.path.isfile(box.live + "/" + rel) else ("link", "write", "link")):
            box.link(rel, L + "b/c") if turn == "link" else box.write(rel, "text"); box.run()
    box.link("a/two.ts", "data.json"); box.run(); box.link("a/two.ts", "nowhere"); box.run(); box.write("a/two.ts", "2"); box.run()
    print("passes: a link that becomes a file or another link and the reverse")
    box.link(".cache/b/nm/@ro", "pkg"); box.run(); box.write(".cache/b/nm/@ro/f", "f"); os.chmod(box.live + "/.cache/b/nm/@ro", 0o555); box.run()
    os.chmod(box.live + "/.cache/b/nm/@ro", 0o755); box.write(".cache/b/nm/@ro/f", "g"); os.chmod(box.live + "/.cache/b/nm/@ro", 0o555); box.run()
    print("passes: a read-only folder of node_modules, with and without a turned link in it")
    stage = box.stage("s", {"a/two.ts": "stage two", "a/staged.ts": "s", "new/folder/z.ts": "z", SEALED: json.dumps({"check": {"commands": ["y"]}, "more": 1})}, ["b/other.txt", "a/data.json"])
    box.run(stage); assert open(box.at("a/two.ts")).read() == "stage two" and not os.path.lexists(box.at("a/data.json"))
    assert box.run(stage) == (0, 0), "the same stage again lays nothing"
    box.stage("s", {"a/two.ts": "stage 2nd"}); assert box.run(stage)[0] > 0 and open(box.at("a/two.ts")).read() == "stage 2nd"
    box.run(); assert open(box.at("a/two.ts")).read() == open(box.live + "/a/two.ts").read() and not os.path.lexists(box.at("new"))
    print("passes: a stage over live, the same stage again lays 0, without it live's text is back")
    with open(box.at("a/two.ts"), "a") as out: out.write("dirt")
    os.remove(box.at("a/one.ts")); os.remove(box.at("alias")); os.symlink(box.live + "/b", box.at("alias")); box.write("stray/s.txt", "s", box.base + "/m"); box.write("a/🧬️schema/.new", "s", box.base + "/m"); os.symlink(box.live, box.at("a/🧬️schema/way-out"))
    with open(box.at(".cache/b/nm/@s/plain/i.js"), "a") as out: out.write("dirt")
    with open(box.at(SEALED), "a") as out: out.write(" ")
    os.chmod(box.at("b/c"), 0o500); box.run()
    for rel in ("a", "b/c", ".cache", ".cache/b/nm/@s"):
        discard(box.at(rel)); os.symlink(os.path.join(box.live, rel), box.at(rel)); box.run()
        assert not os.path.islink(box.at(rel))
    os.rename(box.base + "/m", box.root + "/away"); os.symlink(box.live, box.base + "/m"); box.run(); assert "standing copy new" in box.how
    sweep(box.base); discard(box.root + "/away")
    print("passes: what the last run changed, deleted, added or replaced by links into live is put right, live untouched")
    os.remove(box.base + "/record.json"); box.write("stray.txt", "s", box.base + "/m"); assert box.run()[0] > 20 and "standing copy new" in box.how
    assert [n for n in os.listdir(box.base) if n.startswith(".gone-")]; sweep(box.base); assert not [n for n in os.listdir(box.base) if n.startswith(".gone-")]
    print("passes: without a record the copy is moved aside and laid whole")
    between(box)
    print("passes: a run cut off in the middle of laying leaves no record, the next one lays whole; cut off between plan and laying, the copy and its record stay as they were")
    assert taken(box.base) is None and box.run(lock=None) is None and "thrown away" in box.how
    program = f"import importlib.util as u,sys;sys.dont_write_bytecode=True;s=u.spec_from_file_location('w',{os.path.abspath(__file__)!r});w=u.module_from_spec(s);s.loader.exec_module(w);print(w.taken(sys.argv[1]) is None)"
    other = lambda: subprocess.run([sys.executable, "-I", "-c", program, box.base], capture_output=True, text=True).stdout.strip()
    assert other() == "True"; os.close(box.lock); assert other() == "False"; box.lock = taken(box.base); assert box.lock is not None
    print("passes: while one run holds the standing copy, another, also of another program, lays a fresh one")

def chance(box, rounds, seed=1):
    """🎲️ Random changes of live, of the copy and of the stage, after each the comparison with the fresh way."""
    rnd = random.Random(seed)
    keep = {"package.json", "📋️project.json", SEALED, "a/one.ts", "node_modules", ".cache", ".cache/b", ".cache/b/nm"}
    free = lambda rel: rel not in keep and not any(k.startswith(rel + "/") for k in keep)
    stages = [None, box.stage("p", {"a/two.ts": "p", "b/p/q.ts": "q"}), box.stage("q", {"a/staged.ts": 'import "../b/c/three.ts"'}, ["a/data.json", "b/other.txt"])]
    stage, total = None, [0, 0]
    for step in range(rounds):
        rows = seen(box.live)
        everything = sorted(rel for rel in rows if free(rel) and "🧬️schema" not in rel and rel.split("/")[0] != "new")
        folders = ["", "a", "b", "b/c", ".cache/b/nm", ".cache/b/nm/@s"] + [rel for rel in everything if rows[rel][0] == "folder"]
        folder = rnd.choice(folders)
        rel = rnd.choice(everything) if everything and rnd.random() < .6 else os.path.join(folder, f"n{rnd.randint(0, 5)}" + rnd.choice(["", ".ts", ".json"]))
        if folder == "" and rel.startswith("n"): rel = "a/" + rel
        kind = rnd.choice(["write", "write", "delete", "folder", "link", "into", "mode", "copy", "copy", "stage", "cut"])
        if kind == "write": box.write(rel, f"text {step}")
        elif kind == "delete": box.clear(rel)
        elif kind == "folder": box.write(rel + f"/in{rnd.randint(0, 3)}", str(step))
        elif kind == "link": box.link(rel, rnd.choice(["two.ts", "..", "nowhere", "../b"]))
        elif kind == "into": box.link(rel, L + rnd.choice(["a/two.ts", "b", "b/c"]))
        elif kind == "mode" and rel in rows and rows[rel][0] == "file": os.chmod(box.live + "/" + rel, rnd.choice([0o755, 0o644, 0o600]))
        elif kind == "mode" and rel in rows and rows[rel][0] == "folder" and rel.startswith(".cache/"): os.chmod(box.live + "/" + rel, rnd.choice([0o555, 0o755, 0o700]))
        elif kind == "copy":
            held = sorted(seen(box.base + "/m"))
            for victim in rnd.sample(held, min(3, len(held))):
                path = box.at(victim)
                if not os.path.lexists(path) or os.path.realpath(os.path.dirname(path)) != os.path.dirname(path): continue
                os.chmod(os.path.dirname(path), 0o755)
                act = rnd.choice(["dirt", "gone", "live", "stray"])
                if act == "dirt" and os.path.isfile(path) and not os.path.islink(path): open(path, "a").write("dirt")
                elif act == "stray": open(os.path.join(os.path.dirname(path), f"stray{step}"), "w").write("s")
                elif act in ("gone", "live"):
                    discard(path) if os.path.isdir(path) and not os.path.islink(path) else os.remove(path)
                    if act == "live": os.symlink(os.path.join(box.live, victim), path)
        elif kind == "stage": stage = rnd.choice(stages)
        elif kind == "cut" and rnd.random() < .5:
            with contextlib.suppress(FileNotFoundError): os.remove(box.base + "/record.json")
        laid, removed = box.run(stage); total[0] += laid; total[1] += removed
        if step % 3 == 0: assert box.run(stage) == (0, 0), (step, kind, rel, box.how)
        sweep(box.base)
    print(f"passes: {rounds} random changes, each equal to the fresh way, every third followed by a run that lays nothing ({total[0]} entries laid, {total[1]} removed)")

def test():
    """🧪️ Only in temporary folders: the standing copy equals the fresh one."""
    global ROOM
    ROOM = 1 << 20
    for part in (cases, handed, lambda box: chance(box, 200)):
        root = os.path.realpath(tempfile.mkdtemp(prefix="wpt"))
        try:
            box = Box(root); part(box); os.close(box.lock)
        finally: discard(root)

if __name__ == "__main__":
    try:
        test() if sys.argv[1:] == ["--test"] else main()
    except SystemExit:
        raise
    except BaseException as error:
        if sys.argv[1:] == ["--test"]: raise
        stop(2, f"[would-promote] DOUBT, the tool failed: {type(error).__name__}: {error}")
