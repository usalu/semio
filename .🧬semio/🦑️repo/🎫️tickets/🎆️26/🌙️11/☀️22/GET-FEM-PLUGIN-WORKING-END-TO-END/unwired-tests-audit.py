#!/usr/bin/env python3
"""🔎 Read-only audit: Rust test files in the FEM plugin and plugin-module scopes that no Cargo target compiles.

Writes fem-unwired-tests-audit.md next to this script. Reads only; runs no cargo, no git.
Related: https://doc.rust-lang.org/reference/items/modules.html#the-path-attribute
"""
import json
import os
import posixpath
import re
import tomllib
from collections import defaultdict, deque

REPO = r"C:\semio"
HERE = os.path.dirname(os.path.abspath(__file__))
REPORT = os.path.join(HERE, "fem-unwired-tests-audit.md")
SCOPES = ["✏️s/🔌️plugins/🏗️fem", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"]
SKIP_DIRS = {"node_modules", "target", ".git", ".cache", ".🧬semio"}
TEXT_EXT = {".rs", ".toml", ".json", ".md", ".py", ".sh", ".ts", ".js", ".ps1", ".yml", ".yaml", ".txt"}
TEST_DIR = "🧪️tests"
RS = "🦀️.rs"
FEATURE = "🥒️.feature"
MAX_TEXT = 2_000_000
LEAD_TERMS = [
    "set-result-display",
    "set_result_display",
    "a_failed_typed_start_closes_its_pending_command_and_frees_its_gesture_slot",
    "inline-interaction-and-latest-wins",
]

MOD_PATH = re.compile(r'#\[\s*path\s*=\s*"([^"]+)"\s*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;')
MOD_PLAIN = re.compile(r'(?m)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;')
INCLUDE = re.compile(r'\binclude!\s*\(\s*(?:"([^"]*)"|([^)\s]))')
TEST_ATTR = re.compile(r'(?m)^\s*#\[\s*(?:[A-Za-z_]\w*::)*(?:test|rstest|test_case)\s*[(\]]')
TOKEN = re.compile(r'[^\s"\'`()\[\],;<>=]*' + re.escape(RS))

CACHE = {}
UNPARSABLE = []


SEPARATORS = " \t\r\n\"'`()[],;<>="
MENTION_CACHE = os.path.join(HERE, "🗑️generated", "unwired-tests-audit.cache.json")


def load_cache():
    try:
        with open(MENTION_CACHE, encoding="utf-8") as fh:
            return json.load(fh)
    except (OSError, ValueError):
        return {}


def save_cache(data):
    os.makedirs(os.path.dirname(MENTION_CACHE), exist_ok=True)
    with open(MENTION_CACHE, "w", encoding="utf-8") as fh:
        json.dump(data, fh, ensure_ascii=False)


def mention_tokens(txt):
    out = []
    i = txt.find(RS)
    while i != -1:
        j = i
        while j > 0 and len(txt) - j < 4096 and i - j < 300 and txt[j - 1] not in SEPARATORS:
            j -= 1
        out.append(txt[j:i + len(RS)].replace("\\", "/"))
        i = txt.find(RS, i + len(RS))
    return out


def read(rel):
    if rel.endswith((".rs", ".toml")):
        if rel not in CACHE:
            CACHE[rel] = read_raw(rel)
        return CACHE[rel]
    return read_raw(rel)


def read_raw(rel):
    with open(os.path.join(REPO, rel.replace("/", os.sep)), encoding="utf-8", errors="replace") as fh:
        return fh.read()


def norm(p):
    return posixpath.normpath(p.replace("\\", "/"))


def strip_comments(text):
    return "\n".join(line for line in text.split("\n") if not line.lstrip().startswith("//"))


def under(a, b):
    return b == "" or a == b or a.startswith(b + "/")


def walk():
    rs, manifests, texts = set(), [], []
    stack = [REPO]
    while stack:
        d = stack.pop()
        try:
            entries = list(os.scandir(d))
        except OSError:
            continue
        for e in entries:
            if e.is_dir(follow_symlinks=False):
                if e.name not in SKIP_DIRS:
                    stack.append(e.path)
            elif e.is_file(follow_symlinks=False):
                rel = norm(os.path.relpath(e.path, REPO))
                ext = os.path.splitext(e.name)[1]
                if e.name == "Cargo.toml":
                    manifests.append(rel)
                if ext == ".rs":
                    rs.add(rel)
                if ext in TEXT_EXT and e.stat(follow_symlinks=False).st_size <= MAX_TEXT:
                    texts.append(rel)
    return rs, manifests, texts


def owner(path, dirs):
    p = posixpath.dirname(path)
    while True:
        if p in dirs:
            return p
        if p == "":
            return None
        p = posixpath.dirname(p)


def auto_targets(d, rs, pkg_dirs):
    pre = d + "/" if d else ""
    out = []
    for p in rs:
        if not p.startswith(pre) or owner(p, pkg_dirs) != d:
            continue
        parts = p[len(pre):].split("/")
        if parts[0] in ("tests", "examples", "benches") and (len(parts) == 2 or (len(parts) == 3 and parts[2] == "main.rs")):
            out.append("/".join(parts))
        elif parts[:2] == ["src", "bin"] and (len(parts) == 3 or (len(parts) == 4 and parts[3] == "main.rs")):
            out.append("/".join(parts))
    return out


def build_graph(rs, roots):
    parent, kind = {}, {}
    dead_refs, dynamic, unresolved_mod, heuristic = [], [], [], set()
    q = deque()
    for f in sorted(roots):
        parent[f] = ("Cargo.toml:" + ", ".join(sorted(roots[f])), "root")
        kind[f] = "root"
        q.append(f)

    def visit(tgt, lit, k, src, heur=False):
        if tgt in rs:
            if tgt not in parent:
                parent[tgt] = (src, k)
                kind[tgt] = k
                q.append(tgt)
            if heur:
                heuristic.add(tgt)
        else:
            dead_refs.append((src, lit, k))

    pops = 0
    while q:
        f = q.popleft()
        pops += 1
        if pops % 500 == 0:
            print("graph pops %d queue %d" % (pops, len(q)), flush=True)
        text = strip_comments(read(f))
        d = posixpath.dirname(f)
        mod_rs = kind[f] in ("root", "path") or posixpath.basename(f) == "mod.rs"
        base = d if mod_rs else posixpath.join(d, posixpath.splitext(posixpath.basename(f))[0])
        spans = []
        for m in MOD_PATH.finditer(text):
            spans.append(m.span())
            visit(norm(posixpath.join(d, m.group(1))), m.group(1), "path", f)
        for m in INCLUDE.finditer(text):
            if m.group(1) is None:
                dynamic.append(f)
                continue
            visit(norm(posixpath.join(d, m.group(1))), m.group(1), "path", f)
        for m in MOD_PLAIN.finditer(text):
            if any(s <= m.start() < e for s, e in spans):
                continue
            name = m.group(1)
            cands = [
                (posixpath.join(base, name + ".rs"), False),
                (posixpath.join(base, name, "mod.rs"), False),
                (posixpath.join(base, name, RS), True),
            ]
            hit = next(((c, h) for c, h in cands if c in rs), None)
            if hit:
                visit(norm(hit[0]), name, "mod", f, hit[1])
            else:
                unresolved_mod.append((f, name, base))
    return parent, kind, dead_refs, dynamic, unresolved_mod, heuristic


def chain(f, parent):
    out, seen = [f], {f}
    while True:
        src, _ = parent[f]
        if src in parent and src not in seen:
            out.append(src)
            seen.add(src)
            f = src
        else:
            out.append(src)
            return " <- ".join(out)


def main():
    rs, manifests, texts = walk()
    parsed = {}
    for m in manifests:
        try:
            parsed[m] = tomllib.loads(read(m))
        except (tomllib.TOMLDecodeError, UnicodeDecodeError) as ex:
            UNPARSABLE.append((m, str(ex)))
    pkg_dirs = {posixpath.dirname(m) for m, data in parsed.items() if "package" in data}

    roots, missing = defaultdict(set), []
    for m, data in parsed.items():
        if "package" not in data:
            continue
        d = posixpath.dirname(m)
        declared = []
        if isinstance(data.get("lib"), dict) and "path" in data["lib"]:
            declared.append(data["lib"]["path"])
        for key in ("bin", "test", "bench", "example"):
            for t in data.get(key, []) or []:
                if isinstance(t, dict) and "path" in t:
                    declared.append(t["path"])
        if isinstance(data.get("build"), str):
            declared.append(data["build"])
        for p in declared:
            t = norm(posixpath.join(d, p))
            if t in rs:
                roots[t].add(m)
            else:
                missing.append((m, p))
        for p in ["src/lib.rs", "src/main.rs", "build.rs"] + auto_targets(d, rs, pkg_dirs):
            t = norm(posixpath.join(d, p))
            if t in rs:
                roots[t].add(m)

    parent, kind, dead_refs, dynamic, unresolved_mod, heuristic = build_graph(rs, roots)
    reach = set(parent)
    reach_by_dir = defaultdict(list)
    for f in reach:
        reach_by_dir[posixpath.dirname(f)].append(f)

    manifest_set = set(manifests)
    mentions = defaultdict(set)
    cache = load_cache()
    fresh = {}
    for n, t in enumerate(texts):
        if n % 20000 == 0:
            print("mention scan %d/%d" % (n, len(texts)), flush=True)
        try:
            st = os.stat(os.path.join(REPO, t.replace("/", os.sep)))
        except OSError:
            continue
        key = [st.st_mtime_ns, st.st_size]
        hit = cache.get(t)
        if hit is not None and hit[0] == key:
            toks = hit[1]
        else:
            try:
                txt = read(t)
            except OSError:
                continue
            toks = mention_tokens(txt) if RS in txt else []
        fresh[t] = [key, toks]
        d = posixpath.dirname(t)
        for tok in toks:
            for base_ in {d, ""}:
                c = norm(posixpath.join(base_, tok)) if base_ else norm(tok)
                if c in rs and c != t:
                    mentions[c].add(t)
    save_cache(fresh)

    def feature_driven(f):
        d = posixpath.dirname(f)
        while d and posixpath.basename(d) != TEST_DIR:
            if os.path.exists(os.path.join(REPO, d.replace("/", os.sep), FEATURE)):
                return True
            d = posixpath.dirname(d)
        return False

    def is_reached(f):
        return f in reach or f in manifest_set or feature_driven(f)

    def classify(c):
        srcs = sorted(mentions.get(c, ()))
        reasons = []
        for s in srcs:
            if not s.endswith((".rs", ".toml")):
                reasons.append("named in non-Rust file " + s)
            elif is_reached(s):
                reasons.append("named by wired file " + s)
        dc = posixpath.dirname(c)
        for f in dynamic:
            if posixpath.dirname(f) == dc:
                reasons.append("dynamic include! in wired " + f)
        for f, name, base in unresolved_mod:
            if under(c, posixpath.join(base, name)) and posixpath.join(base, name) != c:
                reasons.append("unresolved mod " + name + " in " + f)
        status = "undecided" if reasons else "unwired"
        return status, reasons, srcs

    def host_for(c):
        d = posixpath.dirname(c)
        while True:
            hosts = sorted(reach_by_dir.get(d, []), key=lambda f: (posixpath.basename(f) not in (RS, "mod.rs"), f))
            if hosts:
                h = hosts[0]
                return h, posixpath.relpath(c, posixpath.dirname(h) or ".")
            if d == "":
                return None, None
            d = posixpath.dirname(d)

    in_scope = lambda p: any(p.startswith(s + "/") for s in SCOPES)
    all_rs_scope = sorted(p for p in rs if in_scope(p))
    cands = []
    for p in all_rs_scope:
        n = len(TEST_ATTR.findall(strip_comments(read(p))))
        if TEST_DIR in p.split("/")[:-1] or n > 0:
            cands.append((p, n))

    def owner_manifest(c):
        o = owner(c, pkg_dirs)
        if o is None:
            return "none"
        return (o + "/Cargo.toml") if o else "Cargo.toml"

    rows_unwired, rows_und, wired_n, helpers = [], [], 0, 0
    for c, n in cands:
        if c in reach or feature_driven(c):
            wired_n += 1
            continue
        if TEST_DIR not in c.split("/")[:-1] and n == 0:
            continue
        if n == 0:
            helpers += 1
        status, reasons, srcs = classify(c)
        host, rel = host_for(c)
        hostcell = ("`" + chain(host, parent) + "`") if host else "none (no wired ancestor)"
        wiring = ("`#[path = \"%s\"] mod <name>;` in `%s`" % (rel, host)) if host else "none"
        if status == "undecided":
            rows_und.append((c, n, "; ".join(reasons), wiring))
        else:
            note = ("only named by unreachable: " + ", ".join(srcs)) if srcs else ""
            rows_unwired.append((c, n, owner_manifest(c), hostcell, wiring, note))

    lead_rows = []
    for p in sorted(rs):
        txt = read(p)
        hit = [t for t in LEAD_TERMS if t in p or t in txt]
        if not hit:
            continue
        n = len(TEST_ATTR.findall(strip_comments(txt)))
        if p in reach or feature_driven(p):
            st = "wired: " + chain(p, parent)
        elif in_scope(p):
            st = classify(p)[0]
        else:
            st = "outside scope: " + classify(p)[0]
        lead_rows.append((p, n, ", ".join(hit), st))

    unres_scope = [r for r in dead_refs if in_scope(r[0])]
    unres_mod_scope = [r for r in unresolved_mod if in_scope(r[0])]

    test_total_unwired = sum(r[1] for r in rows_unwired)
    test_total_und = sum(r[1] for r in rows_und)
    scope_rs = len(all_rs_scope)
    fem_rs = sum(1 for p in all_rs_scope if p.startswith(SCOPES[0] + "/"))

    out = []
    w = out.append
    w("# 🔎 FEM and Plugin Unwired Test Audit\n")
    w("Read-only audit generated by `unwired-tests-audit.py` in this ticket folder. No product or test file was edited and no cargo or git command was run.\n")
    w("## Summary\n")
    w("- Rust files in scope: %d (FEM %d, plugin modules %d)" % (scope_rs, fem_rs, scope_rs - fem_rs))
    w("- Test candidates in scope (under a `🧪️tests` folder or with a test attribute): %d" % len(cands))
    w("- Wired (reachable from a Cargo target): %d" % wired_n)
    w("- Unwired (no wiring, no mention): %d files, %d test functions" % (len(rows_unwired), test_total_unwired))
    w("- Undecided: %d files, %d test functions" % (len(rows_und), test_total_und))
    w("- Helper files with no test attribute, unwired: %d" % helpers)
    w("- Manifests parsed: %d (unparsable: %d); missing declared targets: %d; unresolved wiring references in scope: %d; unresolved plain `mod` in scope: %d\n"
      % (len(parsed), len(UNPARSABLE), len(missing), len(unres_scope), len(unres_mod_scope)))

    w("## Unwired test files\n")
    w("| File (relative to C:\\semio) | Test fns | Owning manifest | Nearest wired chain | Suggested wiring | Note |")
    w("|---|---|---|---|---|---|")
    for c, n, om, hc, wr, note in rows_unwired:
        w("| `%s` | %d | `%s` | %s | %s | %s |" % (c, n, om, hc, wr, note))
    w("")
    w("## Undecided\n")
    w("| File | Test fns | Reasons | Suggested wiring |")
    w("|---|---|---|---|")
    for c, n, reasons, wr in rows_und:
        w("| `%s` | %d | %s | %s |" % (c, n, reasons, wr))
    w("")
    w("## Known leads\n")
    w("Files matching the two leads from the ticket, plus the law name, anywhere in the Rust corpus.\n")
    w("| File | Test fns | Matched term | Status |")
    w("|---|---|---|---|")
    for p, n, hit, st in lead_rows:
        w("| `%s` | %d | %s | %s |" % (p, n, hit, st))
    w("")
    w("## Unresolved references inside scope\n")
    for src, lit, k in unres_scope[:200]:
        w("- `%s`: %s reference `%s` does not resolve to a Rust file" % (src, k, lit))
    for f, name, base in unres_mod_scope[:200]:
        w("- `%s`: `mod %s;` does not resolve under `%s`" % (f, name, base))
    if not unres_scope and not unres_mod_scope:
        w("None.")
    w("")
    w("## Method\n")
    w("1. Walk C:\\semio, skipping `node_modules`, `target`, `.git` and `.🧬semio` (tickets), and collect `.rs`, `Cargo.toml` and text files.")
    w("2. Parse every `Cargo.toml` with `tomllib`. Roots are the declared `[lib] path`, `[[bin]]`, `[[test]]`, `[[bench]]`, `[[example]]` and `build` paths, plus cargo's default and auto-discovered targets (`src/lib.rs`, `src/main.rs`, `build.rs`, `src/bin/*`, `tests/*`, `benches/*`, `examples/*`) that exist and belong to that package.")
    w("3. Breadth-first graph from the roots. Edges: `#[path = \"...\"] mod x;` (resolved against the declaring file's directory), `include!(\"...\")` with a literal path, and plain `mod x;` resolved to `base/x.rs`, `base/x/mod.rs`, then `base/x/🦀️.rs` (the last one is flagged heuristic). Base is the file's directory for crate roots, `mod.rs` and `#[path]`-loaded files, otherwise the directory named after the file stem. Lines that start with `//` are ignored.")
    w("4. Candidates are scope files under a `🧪️tests` folder or with a `#[test]`, `#[x::test]`, `#[rstest]` or `#[test_case]` attribute. A candidate not in the graph is wired-missing.")
    w("5. Undecided means the file is named by a non-Rust text file, by a wired Rust or manifest file outside a wiring construct, by a dynamic `include!` in its own directory, or by an unresolved plain `mod` covering its path. Everything else unreached is unwired.")
    w("6. Nearest wired chain: walk up the candidate's ancestor directories and take the first reachable `.rs` file that lives there (preferring `🦀️.rs` and `mod.rs`). The suggested `#[path]` line is relative to that file.\n")
    heur_n = len(heuristic)
    w("Heuristic `mod x;` resolutions via `x/🦀️.rs` in the graph: %d.\n" % heur_n)
    w("## Limits\n")
    w("- Reachability is a graph over Cargo target paths, `#[path]`, literal `include!` and plain `mod`. It ignores `#[cfg(...)]` gating, so a cfg-disabled module still counts as wired.")
    w("- Workspace membership is not checked. A target counts as a cargo test target if some manifest declares it, even if the package is not a workspace member or is only built as a dependency, so 'wired' can overstate what `cargo test` runs.")
    w("- Macro-generated `mod` items, `include!(concat!(...))` with a non-literal path, and build-script generated paths are not followed. They produce undecided flags only for files in the same directory.")
    w("- Textual mentions are matched by resolving quoted or bare tokens that end in `🦀️.rs` against the file's directory and the repo root. Some mentions in unrelated files can still be missed (for example paths built at runtime).")
    w("- Test counts are attribute lines (`#[test]`, `#[tokio::test]`, `#[rstest]`, `#[test_case]`); tests produced by macros are not counted.")
    w("- Files under `.🧬semio` (tickets), `node_modules`, `target` and `.git` are excluded from both the graph and the mention search.")
    w("- Names are matched exactly, including the U+FE0F variation selector in emoji folder names. A reference that differs only by the selector shows up under unresolved references.")
    w("- Cargo itself is not run, so a file that is wired but fails to compile is still reported as wired.\n")

    with open(REPORT, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(out))
    print("scope_rs=%d candidates=%d wired=%d unwired=%d undecided=%d" % (scope_rs, len(cands), wired_n, len(rows_unwired), len(rows_und)))
    print("unwired_tests=%d undecided_tests=%d unresolved_scope=%d" % (test_total_unwired, test_total_und, len(unres_scope)))


if __name__ == "__main__":
    main()
