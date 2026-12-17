#!/usr/bin/env python3
"""🩹 Re-port unpublished local intent from .cache/f/lost buckets onto the current fleet tree.

Usage: report-lost-intent.py [--since 'YYYY-MM-DD HH:MM'] [--day YYYY-MM-DD] [--retry-conflicts] [--dry-run]
Idempotent: handled buckets are tracked in <ticket>/🗑️generated/report-state.json.
See also: .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/PROCESS-ARTIFACT-STEP-TREE/converge-offline-replica.py
"""
import argparse, datetime as dt, json, os, re, shutil, subprocess, sys, tempfile

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
HERE = os.path.dirname(os.path.abspath(__file__))
GEN = os.path.join(HERE, "🗑️generated")
LOST = os.path.join(ROOT, ".cache", "f", "lost")
STATE = os.path.join(GEN, "report-state.json")
BACKUP = os.path.join(GEN, "report-backup")
REVIEW = os.path.join(GEN, "report-review")
LOCKS = ("Cargo.lock", "bun.lock")
PRIORITY = ("✏️s/🔌️plugins/🏭️process/", "🌎️hub/🧩️compositions/🏭️process/", "contributions", "ShellHost", "wgpu", "🦑️repo/")


def git_blob(blob):
    return subprocess.run(["git", "-C", ROOT, "cat-file", "blob", blob], capture_output=True).stdout


def nearest_base(path, ours):
    """🧭 The history blob of `path` closest to `ours` (HEAD and its last 40 commits): the true base of our local edit. (blob, 'stale') when ours equals a historical blob."""
    cands = []
    head = subprocess.run(["git", "-C", ROOT, "rev-parse", "--verify", "-q", "HEAD:" + path], capture_output=True, text=True).stdout.strip()
    if head:
        cands.append(head)
    log = subprocess.run(["git", "-C", ROOT, "log", "-n", "40", "--format=", "--raw", "--no-abbrev", "--no-renames", "--", path], capture_output=True, text=True).stdout
    for line in log.splitlines():
        f = line.split("\t")[0].split()
        if len(f) >= 5 and set(f[3]) != {"0"} and f[3] not in cands:
            cands.append(f[3])
    best, score = b"", None
    for blob in cands:
        data = git_blob(blob)
        if data == ours:
            return data, "stale"
        with tempfile.TemporaryDirectory() as d:
            open(os.path.join(d, "a"), "wb").write(data)
            open(os.path.join(d, "b"), "wb").write(ours)
            n = subprocess.run(["diff", os.path.join(d, "a"), os.path.join(d, "b")], capture_output=True).stdout.count(b"\n")
        if score is None or n < score:
            best, score = data, n
    if not cands:
        return b"", "new"
    return best, "base"


def merge(ours, base, theirs):
    with tempfile.TemporaryDirectory() as d:
        paths = []
        for n, b in (("ours", ours), ("base", base), ("theirs", theirs)):
            p = os.path.join(d, n)
            open(p, "wb").write(b)
            paths.append(p)
        r = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "ours(lost)", "-L", "base(HEAD)", "-L", "theirs(fleet)"] + paths, capture_output=True)
        return r.returncode, r.stdout


TOKEN = re.compile(rb"\w+|\s|.", re.S)


def _enc(x):
    return b"".join((t if t != b"\n" else b"\x01") + b"\n" for t in TOKEN.findall(x))


def token_merge(out):
    """🔬 Re-merges every diff3 conflict hunk token-wise (minified one-liners); None when any hunk still conflicts."""
    res, side, buf = [], 0, [[], [], []]
    for line in out.splitlines(keepends=True):
        if line.startswith(b"<<<<<<< "):
            side, buf = 1, [[], [], []]
        elif side and line.startswith(b"||||||| "):
            side = 2
        elif side and line.rstrip(b"\n") == b"=======":
            side = 3
        elif side and line.startswith(b">>>>>>> "):
            o, ba, th = [b"".join(x) for x in buf]
            if th == ba or o == th:
                res.append(o)
            elif o == ba:
                res.append(th)
            else:
                rc, m = merge(_enc(o), _enc(ba), _enc(th))
                if rc != 0:
                    return None
                res.append(m.replace(b"\n", b"").replace(b"\x01", b"\n"))
            side = 0
        elif side:
            buf[side - 1].append(line)
        else:
            res.append(line)
    return b"".join(res)


MAX_REMOVED = 40


def removed(theirs, out):
    """➖ How many lines of the fleet file the merge drops: a large number means ours rewrote what the fleet refactored."""
    with tempfile.TemporaryDirectory() as d:
        open(os.path.join(d, "a"), "wb").write(theirs)
        open(os.path.join(d, "b"), "wb").write(out)
        return subprocess.run(["diff", os.path.join(d, "a"), os.path.join(d, "b")], capture_output=True).stdout.count(b"\n< ") + 0


DECL = re.compile(rb"^(?:pub(?:\([a-z]+\))?\s+|export\s+)(?:async\s+)?(?:function|fn|struct|enum|trait|interface|type|const|static)\s+([A-Za-z_][A-Za-z0-9_]*)", re.M)


def new_duplicates(theirs, out):
    """👯 Top-level names the merge declares twice that the fleet file declares once: both sides added the same thing."""
    from collections import Counter
    names = lambda b: DECL.findall(b) + [w.strip().split(b" as ")[-1].replace(b"type ", b"").strip().encode() if isinstance(w, str) else w.strip().split(b" as ")[-1].replace(b"type ", b"").strip() for m in re.findall(rb"^export\s*\{([^}]*)\}", b, re.M) for w in m.split(b",") if w.strip()]
    before, after = Counter(names(theirs)), Counter(names(out))
    return sorted(k.decode() for k, n in after.items() if n > 1 and n > before[k])


def hold(rel, out, note):
    rv = os.path.join(REVIEW, rel)
    os.makedirs(os.path.dirname(rv), exist_ok=True)
    open(rv, "wb").write(out)
    return {"status": "rewrite", "note": note}


def lock_pkgs(name, data):
    t = data.decode("utf8", "replace")
    if name == "Cargo.lock":
        return set(re.findall(r'name = "([^"]+)"\nversion = "([^"]+)"', t))
    return set(re.findall(r'\["((?:@[^"/]+/)?[^"@]+)@([^"]+)"', t))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--since", default="2026-12-14 17:00")
    ap.add_argument("--day", default="2026-12-14")
    ap.add_argument("--retry-conflicts", action="store_true")
    ap.add_argument("--dry-run", action="store_true")
    a = ap.parse_args()
    since = dt.datetime.strptime(a.since, "%Y-%m-%d %H:%M").timestamp()
    d0 = dt.datetime.strptime(a.day, "%Y-%m-%d").timestamp()
    d1 = d0 + 86400
    os.makedirs(GEN, exist_ok=True)
    state = json.load(open(STATE)) if os.path.exists(STATE) else {"buckets": {}}
    stale = set(l.rstrip("\n") for l in open(os.path.join(HERE, "stale-tool-files.txt"), encoding="utf8"))
    tix = ".🧬semio/🦑️repo/🎫️tickets/"
    counts = {}
    new = []
    results = {}
    for b in sorted(os.listdir(LOST)):
        bp = os.path.join(LOST, b)
        if not os.path.isdir(bp) or os.stat(bp).st_ctime < since:
            continue
        prev = state["buckets"].get(b)
        if prev is not None and not (a.retry_conflicts and any(v["status"] in ("conflict", "rewrite") for v in prev.values())):
            continue
        res = {}
        for dp, _, fs in os.walk(bp):
            for f in fs:
                lp = os.path.join(dp, f)
                rel = os.path.relpath(lp, bp)
                st = os.stat(lp)
                if not (d0 <= st.st_mtime < d1):
                    continue
                if "🗑️generated" in rel or rel in stale or (rel.startswith(tix) and "generated" in rel):
                    res[rel] = {"status": "excluded"}
                    continue
                if prev and prev.get(rel, {}).get("status") not in ("conflict", "rewrite"):
                    res[rel] = prev[rel]
                    continue
                res[rel] = handle(rel, lp, a)
        for k, v in res.items():
            counts[v["status"]] = counts.get(v["status"], 0) + 1
        results[b] = res
        if not a.dry_run:
            state["buckets"][b] = res
        new.append(b)
    if not a.dry_run:
        json.dump(state, open(STATE, "w"), ensure_ascii=False, indent=1)
    print("buckets processed:", len(new), "outcomes:", json.dumps(counts, ensure_ascii=False))
    for b in new:
        for rel, v in results[b].items():
            if v["status"] in ("conflict", "rewrite", "lock-adds", "binary", "gone-in-fleet", "merged", "token-merged"):
                pr = "P " if any(p in rel for p in PRIORITY) else "  "
                print(pr + v["status"].ljust(13), b, rel, v.get("note", ""))


def handle(rel, lp, a):
    cur = os.path.join(ROOT, rel)
    ours = open(lp, "rb").read()
    base, kind = nearest_base(rel, ours)
    name = os.path.basename(rel)
    if kind == "stale" or ours == base:
        return {"status": "no-intent"}
    if not os.path.exists(cur):
        return {"status": "gone-in-fleet", "note": "tree file absent"}
    theirs = open(cur, "rb").read()
    if ours == theirs:
        return {"status": "contained"}
    if b"\0" in ours or b"\0" in theirs:
        return {"status": "binary", "note": "differs; take theirs"}
    if name in LOCKS:
        extra = sorted((lock_pkgs(name, ours) - lock_pkgs(name, base)) - lock_pkgs(name, theirs))
        if extra:
            return {"status": "lock-adds", "note": "%d pkgs e.g. %s" % (len(extra), extra[:5])}
        return {"status": "lock-theirs"}
    crlf = b"\r\n" in theirs and b"\r\n" not in ours + base
    work = theirs.replace(b"\r\n", b"\n") if crlf else theirs
    rc, out = merge(ours, base, work)
    if rc == 0:
        if out == work:
            return {"status": "contained"}
        dup = new_duplicates(work, out)
        if dup:
            return hold(rel, out, "duplicate declarations %s" % dup[:4])
        gone = 0 if work == base else removed(work, out)
        if gone > MAX_REMOVED and not a.dry_run:
            return hold(rel, out, "merge drops %d fleet lines" % gone)
        if gone > MAX_REMOVED:
            return {"status": "rewrite", "note": "merge drops %d fleet lines" % gone}
        out = out.replace(b"\n", b"\r\n") if crlf else out
        if not a.dry_run:
            bk = os.path.join(BACKUP, rel)
            os.makedirs(os.path.dirname(bk), exist_ok=True)
            if not os.path.exists(bk):
                shutil.copy2(cur, bk)
            tmp = cur + ".reportlost.tmp"
            open(tmp, "wb").write(out)
            shutil.copymode(cur, tmp)
            os.replace(tmp, cur)
        return {"status": "merged"}
    tm = token_merge(out)
    tm = tm.replace(b"\n", b"\r\n") if tm is not None and crlf else tm
    if tm is not None and new_duplicates(work, tm.replace(b"\r\n", b"\n")):
        return hold(rel, tm, "duplicate declarations %s" % new_duplicates(work, tm.replace(b"\r\n", b"\n"))[:4])
    if tm is not None and work != base and removed(work, tm.replace(b"\r\n", b"\n")) > MAX_REMOVED:
        return hold(rel, tm, "token merge drops fleet lines")
    if tm is not None:
        if not a.dry_run:
            bk = os.path.join(BACKUP, rel)
            os.makedirs(os.path.dirname(bk), exist_ok=True)
            if not os.path.exists(bk):
                shutil.copy2(cur, bk)
            tmp = cur + ".reportlost.tmp"
            open(tmp, "wb").write(tm)
            shutil.copymode(cur, tmp)
            os.replace(tmp, cur)
        return {"status": "token-merged", "note": "verify"}
    if not a.dry_run:
        rv = os.path.join(REVIEW, rel)
        os.makedirs(os.path.dirname(rv), exist_ok=True)
        open(rv, "wb").write(out)
    return {"status": "conflict", "note": "%d conflict(s)" % (rc if rc > 0 else -1)}


if __name__ == "__main__":
    sys.exit(main())
