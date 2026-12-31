#!/usr/bin/env python3
"""🐜 The one way to lay a large copy on this Mac without holding up everybody else's writes: entry by entry (a clone of a single file costs no space; a folder with at most 200 entries below it goes in one clone call, the rule of `🐜️tree-copy` in the framework), in portions with a rest after each, one copy at a time on the whole machine, and only while the sync breathes. A clone of a whole folder in one call holds up every other write on the volume and probably ended the hub's sync twice (30 December 2026, 20:19 and 20:23).
Files, folders and links all count as entries. After every 50 it waits while `hub-slots/quiet` lies there, and while the last beat of the sync is older than 2 s or cannot be read; after 20 minutes without a fresh beat it gives up with exit 75 and never goes on regardless.
Who lays next: the stages named in the file `light-turns/order`, in its order, known by a program argument whose last part begins with such a name; then everybody else, first come first served; whoever has waited 25 minutes at a stretch goes before them and lays to its end. A running copy hands the lock over at its next look when a stage of an earlier place waits, and goes on where it stood once it is first again. Whoever holds the lock and lays nothing for two minutes gives it back by itself, says so, and stands in the line again before the next entry; so a program that computes for ever holds up nobody (31 December 2026: 27 minutes).
From a script: `gentle = importlib.util...("gentle-copy.py")`, then `with gentle.laying() as lay: lay.tree(a, b); lay.file(c, d)`. By hand: gentle-copy.py <folder or file> <target that does not exist>
Tests: gentle-copy.py --test (a minute, small) | --test-writes (24,000 files, 8,000 folders and 4,000 links, half as small trees; a small write every 100 ms beside the copy, longest gap under 1 s; with --past-quiet it does not wait for the quiet mark, for this test only and on the main session's word)."""
import contextlib, ctypes, fcntl, json, os, shutil, stat, subprocess, sys, tempfile, threading, time
HOME = os.path.expanduser("~"); SLOTS = HOME + "/.local/share/semio/hub-slots"; ORDER = HOME + "/.local/share/semio/light-turns/order"; BEAT = HOME + "/Documents/semio/.cache/f/boot/beat.json"
PORTION, LOOK, SMALL, OLDEST_BEAT, PATIENCE, LONGEST, IDLE = 100, 50, 200, 2.0, 1200.0, 1500.0, 120.0
try: _clone = ctypes.CDLL(None, use_errno=True).clonefile
except AttributeError: _clone = None

def beat_age(path):
    """💓️ Seconds since the last beat of the sync, or None when it cannot be read."""
    try: return max(0.0, time.time() - json.load(open(path, encoding="utf8"))["wallMs"] / 1000)
    except (OSError, ValueError, KeyError, TypeError): return None

class Line:
    """🎟️ The waiting copies as files `<place>-<waiting since>-<pid>` beside the lock, and the lock itself. A file of a dead program does not count."""
    def __init__(self, lock, order, names):
        self.lock, self.order, self.names, self.folder, self.held, self.since = open(lock, "a"), order, names, lock + ".line", False, time.time_ns(); self.earned = False; self.idle, self.last, self.guard = IDLE, time.monotonic(), threading.Lock(); os.makedirs(self.folder, exist_ok=True)
    def members(self):
        """🚌️ The names this copy is laid for; a shared turn counts with every stage it holds (named in the title of its stage.json), so it has the place of the most important one."""
        found = []
        for a in self.names:
            n = os.path.basename(a.rstrip("/")); found.append(n)
            if n.startswith("shared-"):
                try: found += [m.strip() for m in json.load(open(os.path.join(a, "stage.json"), encoding="utf8"))["title"].split("share a turn: ", 1)[1].split(",")]
                except (OSError, ValueError, KeyError, IndexError): pass
        return found
    def place(self):
        """🥇️ The place in the order file, 999 when the program lays for no stage named there; read anew each time. A would-promote is always first: one runs at a time, and all others wait for it at a lock of their own."""
        if any(os.path.basename(a) == "would-promote.py" for a in (sys.argv[0], *self.names)): return 0
        try: rows = [n for n in (l.split("#")[0].strip() for l in open(self.order, encoding="utf8")) if n]
        except OSError: return 999
        return next((i for i, n in enumerate(rows) if any(a.startswith(n) for a in self.members())), 999)
    def name(self):
        """🏷️ This copy's file in the line."""
        return f"{self.folder}/{self.place()}-{self.since}-{os.getpid()}"
    def others(self):
        """👥️ Place and start of every other living copy that waits."""
        found = []
        for n in os.listdir(self.folder):
            try: place, since, pid = (int(x) for x in n.split("-")); alive = pid != os.getpid(); alive and os.kill(pid, 0)
            except ValueError: continue
            except PermissionError: pass
            except ProcessLookupError:
                with contextlib.suppress(FileNotFoundError): os.unlink(self.folder + "/" + n)
                continue
            if alive: found.append((place, since))
        return found
    def take(self):
        """🔒️ Waits until this copy is first and the lock is free."""
        mine = None; told = 0
        def rank(place, since): return (-1, since) if time.time_ns() - since > LONGEST * 1e9 else (place, since)
        try:
            while True:
                name = self.name()
                if name != mine:
                    open(name, "w").close(); old, mine = mine, name
                    if old: os.unlink(old)
                if all(rank(*o) > rank(int(os.path.basename(mine).split("-")[0]), self.since) for o in self.others()):
                    try: fcntl.flock(self.lock, fcntl.LOCK_EX | fcntl.LOCK_NB); self.last = time.monotonic(); self.held = True; self.earned = time.time_ns() - self.since > LONGEST * 1e9; return
                    except BlockingIOError: pass
                if time.monotonic() - told > 60 or not told: print(f"[gentle-copy] waits: another copy is being laid, {len(self.others())} others wait", file=sys.stderr, flush=True); told = time.monotonic()
                time.sleep(.2)
        finally:
            if mine:
                with contextlib.suppress(FileNotFoundError): os.unlink(mine)
    def give_way(self):
        """🤝️ Hands the lock over when a stage of an earlier place waits, and returns when it is this copy's turn again. It stands in the line before it lets go, so nobody of a later place slips in."""
        if not self.held or self.earned: return False
        waiting = self.others()
        if not waiting or min(p for p, _ in waiting) >= self.place(): return False
        print("[gentle-copy] gives way to a stage that stands before it in the order", file=sys.stderr, flush=True); self.since = time.time_ns(); open(self.name(), "w").close(); self.held = False; fcntl.flock(self.lock, fcntl.LOCK_UN); self.take(); return True

    def alive(self):
        """🫀️ Called before each entry: notes the time, and stands in the line again when the lock was given back meanwhile."""
        with self.guard:
            self.last = time.monotonic()
            if self.held: return
        print("[gentle-copy] lays again, stands in the line", file=sys.stderr, flush=True); self.since = time.time_ns(); self.take()
    def watch(self):
        """⏳️ Beside the copy: gives the lock back once nothing was laid for `idle` seconds."""
        while not self.lock.closed:
            time.sleep(min(1.0, self.idle / 4))
            with self.guard:
                if self.held and not self.lock.closed and time.monotonic() - self.last > self.idle: self.held = False; fcntl.flock(self.lock, fcntl.LOCK_UN); print(f"[gentle-copy] nothing laid for {self.idle:.0f} s: gives the lock back", file=sys.stderr, flush=True)

class Lay:
    line = None
    def __init__(self, beat, quiet, portion, patience): self.beat, self.quiet, self.portion, self.patience, self.count, self.began, self.waited, self.since, self.known = beat, quiet, portion, patience, 0, time.monotonic(), 0.0, 0, {}
    def ready(self):
        """🚦️ Returns when a portion may be laid."""
        since = told = time.monotonic(); stale = None; said = False
        if self.line: self.line.give_way()
        while True:
            now = time.monotonic(); age = beat_age(self.beat)
            if self.line: self.line.last = now
            late = age is None or age > OLDEST_BEAT; quiet = os.path.exists(self.quiet)
            if not late and not quiet: break
            stale = None if not late else stale or now
            if stale and now - stale > self.patience: print("[gentle-copy] no fresh beat of the sync for %d s, gave up" % self.patience, file=sys.stderr, flush=True); raise SystemExit(75)
            if not said or now - told > 60: print("[gentle-copy] waits: " + ("quiet lies there" if quiet else "the beat of the sync cannot be read" if age is None else "the last beat of the sync is %.0f s old" % age), file=sys.stderr, flush=True); said = True; told = now
            time.sleep(.5)
        waited = time.monotonic() - since; self.waited += waited; self.began += waited
    def step(self, entries=1):
        """🫁️ Counts entries before they are laid; when a portion is full rests as long as it took, 0.05 to 1 s, and looks at the machine twice as often."""
        if self.line: self.line.alive()
        if self.count == 0: self.ready(); self.began = time.monotonic()
        elif self.since + entries > self.portion: time.sleep(min(1.0, max(.05, time.monotonic() - self.began))); self.ready(); self.began = time.monotonic(); self.since = 0
        elif self.since // LOOK != (self.since + entries) // LOOK: self.ready()
        self.count += entries; self.since += entries
    def below(self, path, room):
        """🔢️ The entries below a folder, or None when there are more than `room`, or one that is no file, folder or link."""
        if path in self.known: return self.known[path] if self.known[path] <= room else None
        try: rows = list(os.scandir(path))
        except OSError: return None
        total = len(rows)
        if total > room: return None
        for row in rows:
            if row.is_symlink() or row.is_file(follow_symlinks=False): continue
            if not row.is_dir(follow_symlinks=False): return None
            more = self.below(row.path, room - total)
            if more is None: return None
            total += more
        self.known[path] = total; return total
    def folder(self, path):
        """📁️ One folder with what is missing above it."""
        self.step(); os.makedirs(path, exist_ok=True)
    def link(self, target, path):
        """🔗️ One link."""
        self.step(); os.symlink(target, path)
    def file(self, a, b):
        """📄️ One file, a clone of its own where the volume can; what `a` links to is copied, never the link."""
        self.step()
        if _clone is None or _clone(os.fsencode(os.path.realpath(a)), os.fsencode(b), 0) != 0: shutil.copy2(a, b)
    def tree(self, a, b):
        """🌳️ A whole folder; a small one in one call, else entry by entry. Links stay the links they are, an entry that is removed meanwhile is left out, folders get their rights at the end so that a read-only one can be filled."""
        rights = []
        def lay(x, y):
            try: row = os.lstat(x)
            except FileNotFoundError: return
            if stat.S_ISLNK(row.st_mode):
                try: self.link(os.readlink(x), y)
                except FileNotFoundError:
                    if os.path.lexists(x): raise
            elif stat.S_ISDIR(row.st_mode):
                small = self.below(x, SMALL) if _clone is not None and not os.path.lexists(y) else None
                if small is not None:
                    os.makedirs(os.path.dirname(y), exist_ok=True); self.step(small + 1)
                    if _clone(os.fsencode(x), os.fsencode(y), 1) == 0: return
                self.folder(y)
                try: names = os.listdir(x)
                except FileNotFoundError: return
                rights.append((y, row.st_mode & 0o7777))
                for n in names: lay(os.path.join(x, n), os.path.join(y, n))
            elif stat.S_ISREG(row.st_mode):
                try: self.file(x, y)
                except FileNotFoundError:
                    if os.path.lexists(x): raise
        lay(a, b)
        for to, mode in reversed(rights): os.chmod(to, mode)

@contextlib.contextmanager
def laying(beat=BEAT, quiet=SLOTS + "/quiet", lock=SLOTS + "/copy.lock", portion=PORTION, patience=PATIENCE, order=ORDER, names=None, idle=IDLE):
    """🔒️ Holds the lock of the machine while copies are laid, in the order of the line; the kernel frees it when the program ends, however it ends."""
    os.makedirs(os.path.dirname(lock), exist_ok=True)
    line = Line(lock, order, sys.argv[1:] if names is None else names)
    line.idle = idle
    with line.lock:
        line.take(); threading.Thread(target=line.watch, daemon=True).start(); lay = Lay(beat, quiet, portion, patience); lay.line = line
        try: yield lay
        finally:
            with line.guard: line.held = False; line.lock.close()

def seen(root):
    rows = []
    for base, names, files in os.walk(root):
        for n in names + files:
            p = os.path.join(base, n); r = os.path.relpath(p, root)
            rows.append((r, "link", os.readlink(p)) if os.path.islink(p) else (r, oct(os.stat(p).st_mode), open(p, "rb").read() if os.path.isfile(p) else b""))
    return sorted(rows)

def test():
    with tempfile.TemporaryDirectory() as d:
        beat, quiet, lock = d + "/beat.json", d + "/quiet", d + "/copy.lock"; stop = threading.Event(); late = threading.Event(); turn = threading.Lock()
        def beating():
            while not stop.is_set():
                with turn:
                    if not late.is_set(): open(beat + ".n", "w").write(json.dumps({"wallMs": time.time() * 1000})); os.replace(beat + ".n", beat)
                time.sleep(.05)
        threading.Thread(target=beating, daemon=True).start(); time.sleep(.2); own = dict(beat=beat, quiet=quiet, lock=lock, portion=50, order=d + "/order")
        os.makedirs(d + "/a/🧪️x/empty"); os.makedirs(d + "/a/closed")
        for i in range(300): open(f"{d}/a/🧪️x/f{i}", "w").write(str(i))
        open(d + "/a/closed/k", "w").write("k"); os.symlink("🧪️x", d + "/a/dir-link"); os.symlink("nowhere", d + "/a/broken"); os.chmod(d + "/a/🧪️x/f1", 0o755); os.chmod(d + "/a/closed", 0o555)
        os.makedirs(d + "/a/small/s/t"); os.makedirs(d + "/a/edge"); open(d + "/a/small/s/t/z", "w").write("z"); os.symlink("s", d + "/a/small/l"); [open(f"{d}/a/edge/{i}", "w").close() for i in range(200)]
        with laying(**own) as lay:
            assert (lay.below(d + "/a/small", 200), lay.below(d + "/a/edge", 200), lay.below(d + "/a/edge", 199), lay.below(d + "/a/🧪️x", 200)) == (4, 200, None, None), "the counting"
            lay.tree(d + "/a", d + "/b"); lay.file(d + "/a/dir-link/f3", d + "/one"); rows = sum(len(n) + len(f) for _, n, f in os.walk(d + "/a"))
            assert lay.count == rows + 2, "every entry of a small tree counts too"
        assert seen(d + "/a") == seen(d + "/b") and open(d + "/one").read() == "3" and not os.path.islink(d + "/one"), "the copy is the same"
        open(d + "/b/🧪️x/f2", "w").write("new"); assert open(d + "/a/🧪️x/f2").read() == "2", "the copy is its own"
        open(quiet, "w").close(); threading.Timer(1.2, lambda: os.remove(quiet)).start(); t = time.monotonic()
        with laying(**own) as lay: lay.file(d + "/one", d + "/two")
        assert time.monotonic() - t > 1, "waits while quiet lies there"
        late.set(); turn.acquire(); open(beat, "w").write(json.dumps({"wallMs": (time.time() - 60) * 1000})); turn.release(); threading.Timer(1.2, late.clear).start(); t = time.monotonic()
        with laying(**own) as lay: lay.file(d + "/one", d + "/three")
        assert time.monotonic() - t > 1, "waits for a fresh beat"
        late.set(); turn.acquire(); os.remove(beat); turn.release()
        try:
            with laying(**{**own, "patience": 1}) as lay: lay.file(d + "/one", d + "/four")
            raise AssertionError("must give up without a beat")
        except SystemExit as end: assert end.code == 75 and not os.path.exists(d + "/four")
        late.clear(); time.sleep(.2)
        program = f"import importlib.util as u,time;s=u.spec_from_file_location('g',{os.path.abspath(__file__)!r});g=u.module_from_spec(s);s.loader.exec_module(g)\nwith g.laying(lock={lock!r}):print('in',time.time(),flush=True);time.sleep(1);print('out',time.time(),flush=True)"
        two = [subprocess.Popen([sys.executable, "-I", "-c", program], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True) for _ in range(2)]
        spans = sorted([float(l.split()[1]) for l in p.communicate()[0].splitlines()] for p in two); assert len(spans[0]) == len(spans[1]) == 2 and spans[1][0] >= spans[0][1], "a second copier waits"
        stop.set(); os.chmod(d + "/a/closed", 0o755); os.chmod(d + "/b/closed", 0o755)
    print("ok: same content and rights, waits for quiet, beat and another copier, gives up without a beat")

def test_line():
    """🎟️ Real programs at one lock: the order file decides who is next, a running copy gives way to an earlier place and to no other, one that has waited too long goes first, and never do two hold the lock. Nothing depends on time: each program starts when the one before stands in the line, and the running copy looks only when all stand there."""
    program = f"""import importlib.util as u,os,sys,time
s=u.spec_from_file_location('g',{os.path.abspath(__file__)!r});g=u.module_from_spec(s);s.loader.exec_module(g);d,name,older=sys.argv[1:]
real,begin=g.fcntl.flock,g.Line.__init__
def say(w):open(d+'/said','a').write(w+' '+name+chr(10))
def flock(f,how):
    if how==g.fcntl.LOCK_UN:say('out')
    real(f,how)
    if how!=g.fcntl.LOCK_UN:say('in')
def init(self,*a):begin(self,*a);self.since-=int(older)*10**9
g.fcntl.flock,g.Line.__init__=flock,init
with g.laying(lock=d+'/lock',order=d+'/order',names=['/x/'+name+('' if name.endswith('.py') else '-stage')]) as lay:
    while not os.path.exists(d+'/go'):time.sleep(.02)
    while lay.line.give_way():pass
    say('out')"""
    def play(order, *runs):
        with tempfile.TemporaryDirectory() as d:
            open(d + "/order", "w").write(order); open(d + "/said", "w").close(); os.makedirs(d + "/lock.line"); open(d + "/lock.line/0-1-999999", "w").close(); running = []
            for run in runs:
                name, older = run if isinstance(run, tuple) else (run, 0); running.append(subprocess.Popen([sys.executable, "-I", "-c", program, d, name, str(older)], stderr=subprocess.DEVNULL)); end = time.monotonic() + 60
                while not (os.path.getsize(d + "/said") if len(running) == 1 else any(n.endswith(f"-{running[-1].pid}") for n in os.listdir(d + "/lock.line"))):
                    assert time.monotonic() < end and running[-1].poll() is None, "never stood in the line"; time.sleep(.02)
            open(d + "/go", "w").close(); assert [p.wait(60) for p in running] == [0] * len(runs); assert os.listdir(d + "/lock.line") == [], "nothing is left in the line"
            said = [l.split() for l in open(d + "/said")]; inside = None
            for what, name in said:
                assert (inside is None) if what == "in" else inside == name, ("two at once", said); inside = name if what == "in" else None
            return [n for w, n in said if w == "in"]
    order = "first # the word of today\n\nsecond\nthird\n"
    assert play(order, "other", "later", "third", "first") == ["other", "first", "third", "later", "other"], "an unnamed copy gives way to the earliest place"
    assert play(order, "third", "other", "second") == ["third", "second", "third", "other"], "a place gives way to an earlier one only, and goes on before those without one"
    assert play(order, "first", "third", "second", "other") == ["first", "second", "third", "other"], "the first gives way to nobody"
    assert play(order, "third", "first", ("would-promote.py", 0), "other")[-1] == "other", "a would-promote goes before those without a place"
    assert play(order, "third", "would-promote.py", "other") == ["third", "would-promote.py", "third", "other"], "a would-promote goes first whatever its stage"
    assert play("", "a", "b", "c") == ["a", "b", "c"], "without an order first come first served"
    assert play(order, "first", "second", ("other", 1600)) == ["first", "other", "second"], "who has waited too long goes before a place and lays to its end"
    print("ok: the line follows the order file, a running copy gives way, never two at once")

def test_shared():
    """🚌️ A shared turn stands where its most important stage stands, also when `shared-` itself is named further back."""
    with tempfile.TemporaryDirectory() as d:
        os.makedirs(d + "/shared-1-CHECK-ONLY-stage"); open(d + "/order", "w").write("first # word\nsecond\nshared-\n"); json.dump({"title": "CHECK ONLY, never landed: runs that share a turn: other-stage, second-stage"}, open(d + "/shared-1-CHECK-ONLY-stage/stage.json", "w"))
        at = lambda *n: Line(d + "/lock", d + "/order", list(n)).place()
        assert [at(d + "/shared-1-CHECK-ONLY-stage", "/x/turn-0"), at("/x/first-stage"), at("/x/shared-2-CHECK-ONLY-stage"), at("/x/none")] == [1, 0, 2, 999]
    print("ok: a shared turn has the place of its most important stage")
def test_idle():
    """⏳️ A holder that only computes loses the lock to the next one, says so, and lays on after it has stood in the line again; never do two hold it."""
    program = f"""import importlib.util as u,sys,time,os
s=u.spec_from_file_location('g',{os.path.abspath(__file__)!r});g=u.module_from_spec(s);s.loader.exec_module(g);d,name=sys.argv[1:]
def say(w):open(d+'/said','a').write(w+' '+name+chr(10))
with g.laying(beat=d+'/beat',quiet=d+'/quiet',lock=d+'/lock',order=d+'/order',names=[name],idle=1.0) as lay:
    say('has');lay.folder(d+'/'+name)
    if name=='stuck':
        while not os.path.exists(d+'/other'):sum(range(1000))
    lay.folder(d+'/'+name+'/again');say('laid')"""
    with tempfile.TemporaryDirectory() as d:
        stop = threading.Event()
        def beating():
            while not stop.is_set():
                open(d + "/beat.new", "w").write(json.dumps({"wallMs": time.time() * 1000})); os.replace(d + "/beat.new", d + "/beat"); stop.wait(.2)
        threading.Thread(target=beating, daemon=True).start(); time.sleep(.3); open(d + "/order", "w").close(); a = subprocess.Popen([sys.executable, "-I", "-c", program, d, "stuck"], stderr=subprocess.PIPE, text=True)
        while not os.path.exists(d + "/stuck"): time.sleep(.02); assert a.poll() is None
        b = subprocess.Popen([sys.executable, "-I", "-c", program, d, "other"], stderr=subprocess.DEVNULL); assert b.wait(60) == 0; said = a.communicate(timeout=60)[1]; stop.set()
        assert a.returncode == 0 and "gives the lock back" in said and "stands in the line" in said, said; assert os.path.isdir(d + "/stuck/again"); assert open(d + "/said").read().split("\n")[:-1] == ["has stuck", "has other", "laid other", "laid stuck"], open(d + "/said").read()
    print("ok: who computes without laying gives the lock back and lays on later")

def test_writes(files=20000, past_quiet=False):
    with tempfile.TemporaryDirectory(dir=HOME + "/.local/share/semio") as d:
        def folder(k):
            os.makedirs(f"{d}/a/{k}")
            for i in range(200): open(f"{d}/a/{k}/{i}", "w").write("x" * 3000)
            for i in range(40): os.makedirs(f"{d}/a/{k}/d{i}/e"); open(f"{d}/a/{k}/d{i}/e/f", "w").write("y"); os.symlink("e", f"{d}/a/{k}/d{i}/l")
        for k in range(files // 200): folder(k); time.sleep(.05)
        gaps, ages, stop = [], [], threading.Event()
        def watching():
            while not stop.is_set(): ages.append(beat_age(BEAT)); time.sleep(.25)
        def writing():
            last = time.monotonic()
            while not stop.is_set():
                with open(d + "/small", "w") as f: f.write("x"); f.flush(); os.fsync(f.fileno())
                now = time.monotonic(); gaps.append(now - last); last = now; time.sleep(.1)
        def spell(seconds): gaps.clear(); stop.wait(seconds); return max(gaps, default=seconds)
        w = threading.Thread(target=writing, daemon=True); w.start(); threading.Thread(target=watching, daemon=True).start(); alone = spell(10); before = list(ages); gaps.clear(); ages.clear(); t = time.monotonic()
        with laying(**({"quiet": d + "/no-quiet"} if past_quiet else {})) as lay: gaps.clear(); ages.clear(); t = time.monotonic(); lay.tree(d + "/a", d + "/b")
        took = time.monotonic() - t; stop.set(); w.join(60); beside = 60 if w.is_alive() else max(gaps); laid = sum(len(f) for _, _, f in os.walk(d + "/b"))
        print(f"{lay.count} entries, {laid} of them files, in {took:.1f} s, of which waiting {lay.waited:.1f} s; longest gap between small writes {beside:.2f} s, without a copy {alone:.2f} s; oldest beat {max((a for a in ages if a is not None), default=-1):.1f} s, without a copy {max((a for a in before if a is not None), default=-1):.1f} s, unread {ages.count(None)} times", flush=True)
        gone = 0
        for part in ("/a", "/b"):
            for base, _, names in os.walk(d + part):
                for n in names:
                    os.remove(os.path.join(base, n)); gone += 1
                    if gone % 200 == 0: time.sleep(.05)
        assert laid == files + files // 5 and beside < 1, "the gap must stay under 1 s"
    print("ok")

if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]: test(); test_line(); test_shared(); test_idle()
    elif sys.argv[1:2] == ["--test-writes"] and sys.argv[2:] in ([], ["--past-quiet"]): test_writes(past_quiet=bool(sys.argv[2:]))
    elif len(sys.argv) == 3 and not sys.argv[1].startswith("-"):
        a, b = sys.argv[1:]
        if os.path.lexists(b): sys.exit("the target exists: " + b)
        with laying() as lay: lay.tree(a, b) if os.path.isdir(a) else lay.file(a, b)
        print(f"{lay.count} entries laid, waited {lay.waited:.0f} s")
    else: sys.exit(__doc__)
