#!/usr/bin/env python3
"""🚦️ would-promote.py <stage name or folder>... | --live: would the tools still be promotable with these stages on live?

Each run has a copy, a private store and a capture memo of its own, so runs do not meet. Several stages are laid over live in the order given; two that change one file are taken only when the later one was made on the text of the earlier one.

Builds a linked copy of live with the stage's text over it (every file of a promoted closure and every file beside one is a clone of its own, the rest are links, deleted files are left out), and lets the
promoter of that copy capture and stage the entries that hold a changed file into a private store: parsing, imports, computed entry sites, schema constants, named exports and the load of the candidate,
as a promotion does, with no pointer moved and every write below live refused by the kernel (`BOUNDED_NO_WRITE` of bounded.py, which books the memory): nothing below /Users, /private/tmp, /private/var/folders or /Volumes can be written, moved or removed but the folder of the run, which also is its HOME and TMPDIR. No `repo` command is started from the copy. One kernel stands for the others where it holds all their changed files; the door is taken too when it holds one.

Exit 0: captured, one line (or: nothing of it is promoted). Exit 1: the promoter refuses, with its own rows. Exit 2: anything else (doubt, trouble of this tool); never read as 0.
"""
import hashlib, importlib.util, json, os, re, resource, shutil, subprocess, sys, tempfile, time, collections
L = "/Users/ueli/Documents/semio/"
HERE = os.path.dirname(os.path.abspath(__file__))
spec_ = importlib.util.spec_from_file_location("gentle_copy", os.path.join(HERE, "gentle-copy.py")); gentle = importlib.util.module_from_spec(spec_); spec_.loader.exec_module(gentle)
BUN = os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
CACHE = L + ".🧬semio/🦑️repo/⚡️cache/implementation"
SKIP = {".git", ".cache", ".🧬semio"}
CAPTURE = open(os.path.join(HERE, "would-promote-capture.ts"), encoding="utf8").read()
MISSING_MOST = 25
SEALED = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔣️.json"
CLOSED = ("/Users", "/private/tmp", "/private/var/folders", "/Volumes")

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
        os.makedirs(os.path.dirname(kept), exist_ok=True)
        lay.tree(target, kept)
        if os.path.islink(L + "node_modules"): os.symlink(kept, os.path.join(out, "node_modules"))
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
    for folder in walks:
        for base, names, files in os.walk(os.path.join(out, folder)):
            for n in names + files:
                if os.path.islink(os.path.join(base, n)) and n != "node_modules": raise RuntimeError("the copy only links " + os.path.relpath(os.path.join(base, n), out) + ", which the capture walks")
        if os.path.isdir(L + folder) and os.path.islink(os.path.join(out, folder)): raise RuntimeError("the copy only links " + folder + ", which the capture walks")
    store()

def main():
    if len(sys.argv) < 2 or ("--live" in sys.argv and len(sys.argv) != 2): stop(2, "usage: would-promote.py <stage name or folder>... | --live")
    started = time.monotonic()
    folders = [] if sys.argv[1] == "--live" else [(n if os.sep in n else os.path.expanduser("~/.local/share/semio/" + n)).rstrip("/") for n in sys.argv[1:]]
    name = " + ".join(os.path.basename(f) for f in folders) or "live, untouched"
    work = tempfile.mkdtemp(prefix="wp", dir="/private/tmp")
    try:
        judge(folders, name, work, started)
    finally:
        discard(work)
        shutil.rmtree(os.path.expanduser("~/Library/Caches/semio-repo/source-memo/") + hashlib.sha256((work + "/m").encode()).hexdigest()[:20], ignore_errors=True)

def judge(folders, name, work, started):
    tree, mine, deletes = "", {}, set()
    if folders:
        tree = work + "/t/"; os.makedirs(tree)
        mine, deletes = merged(folders, tree)
    listed, walked, listings = manifests()
    touched, reachable = reached(tree, mine, deletes, listed, listings)
    if folders and not touched: stop(0, f"[would-promote] {name}: nothing of it is promoted ({len(mine)} changed or new files and {len(deletes)} deleted, none reached from a promoted file; {time.monotonic() - started:.0f} s)")
    early = look(tree, mine, listed) if mine else []
    if early: stop(1, f"[would-promote] {name}: REFUSED, no machine could promote its tools (first look, {time.monotonic() - started:.0f} s; the sealed promotion refuses a computed entry site that ComputedEntrySites does not declare)\n" + "\n".join("  " + row for row in early[:8]))
    mirror, store = work + "/m", work + "/s"
    os.makedirs(store)
    below = {os.path.relpath(a, L) + "/." for folder in listings if folder and os.path.isdir(L + folder) for a, names, _ in os.walk(L + folder) if not set(os.path.relpath(a, L).split("/")) & (SKIP | {"node_modules", "target"})}
    with gentle.laying() as lay: build(lay, mirror, tree, deletes, mine, {path for files in listed.values() for path in files} | {path for path in reachable if os.path.isfile((tree if path in mine else L) + path)}, walked | {folder[:-2] for folder in below})
    silence(mirror, mine)
    built = time.monotonic() - started
    own = {name: work + "/own/" + folder for name, folder in (("HOME", "home"), ("TMPDIR", "tmp"), ("XDG_CACHE_HOME", "cache"), ("XDG_STATE_HOME", "state"), ("XDG_CONFIG_HOME", "config"))}
    for folder in own.values(): os.makedirs(folder)
    ask, verdict = work + "/ask.json", work + "/verdict.json"
    json.dump({"stage": {**mine, **{path: "deleted" for path in deletes}}, "manifests": listed, "through": touched}, open(ask, "w"))
    environment = {key: value for key, value in os.environ.items() if not key.startswith(("SEMIO_SEALED", "SEMIO_WORKSPACE", "SEMIO_SOURCE"))}
    environment.update(BUN_RUNTIME_TRANSPILER_CACHE_PATH="0", SEMIO_REPO_CHANGES="off", BOUNDED_NO_WRITE=":".join(path for path in CLOSED if os.path.isdir(path)), BOUNDED_WRITE_STILL=work)
    bounded = [sys.executable, "-I", os.path.join(HERE, "..", "FAST-LANDINGS-AND-TESTS", "bounded.py"), "--memory=" + os.environ.get("WOULD_PROMOTE_MEMORY", "1536"), "--minutes=" + os.environ.get("WOULD_PROMOTE_MINUTES", "30"), "--"]
    open(mirror + "/would-promote-capture.ts", "w", encoding="utf8").write(CAPTURE)
    ran = subprocess.run(bounded + ["/usr/bin/env", *(f"{key}={value}" for key, value in own.items()), BUN, mirror + "/would-promote-capture.ts", mirror, store, verdict, ask], cwd=mirror, env=environment, capture_output=True, text=True) 
    log = ran.stdout + ran.stderr
    peak = re.findall(r"\[bounded\] exit \d+, peak (\d+ MB)", log)
    cost = f"copy {built:.0f} s, together {time.monotonic() - started:.0f} s, peak {peak[-1] if peak else 'unknown'}"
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

try:
    main()
except SystemExit:
    raise
except BaseException as error:
    stop(2, f"[would-promote] DOUBT, the tool failed: {type(error).__name__}: {error}")
