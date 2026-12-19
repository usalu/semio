"""🔎 Read-only orphan audit: Rust source files under semio crate scopes that no crate root reaches through mod or #[path] declarations, with a grep check of their top-level public items."""
import os
import re
import subprocess
import unicodedata
from collections import defaultdict
from pathlib import Path

REPO = Path("/Users/ueli/Documents/semio")
TICKET = REPO / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE"
REPORT = TICKET / "orphaned-rust-modules.md"
GENERATED = TICKET / "🗑️generated"
IGNORED = {".cache", "node_modules", "target", ".git", ".lake", ".venv"}
CHECK = [
    "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/⏳️resumable-pack/🦀️.rs",
    "🧰️framework/🔨️modules/🎒️pack/🌱️value/⏳️resumable-document/🦀️.rs",
    "🧰️framework/🔨️modules/🎒️pack/🌱️value/🦀️.rs",
]
TOKEN_STR = re.compile(r'"(?:\\.|[^"\\])*"|r#*"[\s\S]*?"#*|\'(?:\\.|[^\'\\\n])\'')
TOKEN_CMT = re.compile(r'"(?:\\.|[^"\\])*"|r#*"[\s\S]*?"#*|//[^\n]*|/\*[\s\S]*?\*/|\'(?:\\.|[^\'\\\n])\'')
MOD_TOKEN = re.compile(r"\bmod\s+(\w+)\s*([;{])|([{}])")
PATH_ATTR = re.compile(r'#\s*\[\s*path\s*=\s*"([^"]*)"\s*\]')
PUB_ITEM = re.compile(r"\bpub(?:\s*\([^)]*\))?\s+(?:(?:async|unsafe|const|extern)\s+)*(struct|enum|trait|fn|type|const|static|union|mod)\s+([A-Za-z_]\w*)")
HEADER = re.compile(r"^\[\[?([^\]]+?)\]\]?")
KV = re.compile(r'^(name|path)\s*=\s*"([^"]*)"')


def key(name):
    return unicodedata.normalize("NFC", name).replace("\ufe0f", "")


MODRS = {key("🦀️.rs"), "mod.rs", "lib.rs", "main.rs"}
_LS = {}


def listing(d):
    d = str(d)
    if d not in _LS:
        try:
            _LS[d] = {key(n): n for n in os.listdir(d)}
        except OSError:
            _LS[d] = {}
    return _LS[d]


def resolve(base, rel):
    cur = Path(base)
    for comp in rel.split("/"):
        if comp in ("", "."):
            continue
        if comp == "..":
            cur = cur.parent
            continue
        name = listing(cur).get(key(comp))
        if name is None:
            return None
        cur = cur / name
    return cur if cur.is_file() else None


def read(p):
    return Path(p).read_text(encoding="utf-8", errors="replace")


def parse_manifest(text):
    info = {"package": None, "lib": None, "bins": [], "tests": []}
    tgt = None
    for raw in text.splitlines():
        s = raw.strip()
        if not s or s.startswith("#"):
            continue
        if s.startswith("["):
            h = HEADER.match(s)
            tgt = None
            if not h:
                continue
            table, array = h.group(1).strip(), s.startswith("[[")
            if table == "package":
                info["package"] = tgt = {}
            elif table == "lib":
                info["lib"] = tgt = {}
            elif array and table == "bin":
                tgt = {}
                info["bins"].append(tgt)
            elif array and table in ("test", "bench", "example"):
                tgt = {}
                info["tests"].append(tgt)
            continue
        kv = KV.match(s)
        if kv and tgt is not None:
            tgt[kv.group(1)] = kv.group(2)
    return info


def build_crates(manifest_dirs):
    crates, pkg_dirs, excluded = [], set(), set()
    for dp in manifest_dirs:
        md = Path(dp)
        info = parse_manifest(read(md / "Cargo.toml"))
        if info["package"] is None:
            continue
        pkg_dirs.add(dp)
        explicit = []
        if info["lib"] is not None or resolve(md, "src/lib.rs"):
            explicit.append(((info["lib"] or {}).get("path")) or "src/lib.rs")
        for b in info["bins"]:
            explicit.append(b.get("path") or "src/bin/%s.rs" % b.get("name", ""))
        auto = ["src/main.rs"] + [
            "src/bin/" + e if e.endswith(".rs") else "src/bin/%s/main.rs" % e
            for e in listing(md / "src/bin").values()
        ]
        roots, missing = [], []
        for r in explicit:
            f = resolve(md, r)
            if f is None:
                missing.append(r)
            elif str(f) not in roots:
                roots.append(str(f))
        for r in auto:
            f = resolve(md, r)
            if f is not None and str(f) not in roots:
                roots.append(str(f))
        for t in info["tests"]:
            f = resolve(md, t.get("path") or "tests/%s.rs" % t.get("name", ""))
            if f is not None:
                excluded.add(str(f))
        if roots:
            crates.append({
                "name": info["package"].get("name") or md.name,
                "md": dp,
                "manifest": str(md / "Cargo.toml"),
                "roots": roots,
                "scopes": {dp} | {str(Path(r).parent) for r in roots},
                "missing": missing,
            })
    return crates, pkg_dirs, excluded


def clean_of(text):
    def cmt(m):
        s = m.group()
        return re.sub(r"[^\n]", " ", s) if s[:2] in ("//", "/*") else s
    return TOKEN_CMT.sub(cmt, text)


def mask_of(clean):
    return TOKEN_STR.sub(lambda m: "_" * len(m.group()), clean)


def decls(clean, ns):
    stack, out = [], []
    for m in MOD_TOKEN.finditer(ns):
        if m.group(3) == "{":
            stack.append(("o", None))
        elif m.group(3) == "}":
            if stack:
                stack.pop()
        elif m.group(2) == "{":
            pos = m.start()
            b = max(ns.rfind(";", 0, pos), ns.rfind("{", 0, pos), ns.rfind("}", 0, pos)) + 1
            a = PATH_ATTR.search(clean, b, pos)
            stack.append(("m", a.group(1) if a else m.group(1)))
        else:
            pos = m.start()
            b = max(ns.rfind(";", 0, pos), ns.rfind("{", 0, pos), ns.rfind("}", 0, pos)) + 1
            a = PATH_ATTR.search(clean, b, pos)
            chain = tuple(n for k, n in stack if k == "m")
            out.append((m.group(1), chain, a.group(1) if a else None))
    return out


def child_base(p):
    p = Path(p)
    return p.parent if key(p.name) in MODRS else p.parent / p.name[:-3]


def reach_all(roots):
    reach, unresolved, queue = {}, [], []

    def add(p, by):
        k = str(p)
        if k not in reach:
            reach[k] = by
            queue.append(Path(p))

    for r in roots:
        add(r, "<crate root>")
    while queue:
        f = queue.pop()
        clean = clean_of(read(f))
        ns = mask_of(clean)
        for name, chain, pa in decls(clean, ns):
            base = child_base(f).joinpath(*chain) if chain else (f.parent if pa else child_base(f))
            if pa:
                t = resolve(base, pa)
            else:
                t = next((x for x in (resolve(base, name + ".rs"), resolve(base, name + "/🦀️.rs"), resolve(base, name + "/mod.rs")) if x), None)
            if t is None:
                unresolved.append((str(f), name, pa or "(implicit)"))
            else:
                add(t, str(f))
    return reach, unresolved


def depths(ns):
    d, out = 0, [0] * len(ns)
    for i, ch in enumerate(ns):
        out[i] = d
        if ch == "{":
            d += 1
        elif ch == "}":
            d -= 1
    return out


def top_items(f):
    ns = mask_of(clean_of(read(f)))
    dep = depths(ns)
    return [(k, n) for m in PUB_ITEM.finditer(ns) if dep[m.start()] == 0 for k, n in [(m.group(1), m.group(2))]]


GENERIC = {"new", "default", "from", "into", "fmt", "get", "set", "len", "run", "main", "build", "name", "value", "id", "text", "count", "list", "number", "flag", "object", "environment", "test"}


def word_hits(names, idents, rs_files, own_set):
    wanted, hits, file_info = set(names), {}, {}
    for f in rs_files:
        if f in own_set:
            continue
        text = read(f)
        tokens = set(re.findall(r"\w+", text))
        found = wanted & tokens
        if not found:
            continue
        strict = {n for n in found if n not in GENERIC and re.search(r"::\s*%s\b|\buse\b[^;]*?\b%s\b" % (n, n), text, re.S)}
        file_info[f] = (tokens & idents, strict)
        for n in found:
            hits.setdefault(n, {"live": set()})["live"].add(f)
    return hits, file_info


def ancestors(f, top_set):
    out, d = [], os.path.dirname(f)
    while True:
        out.append(d)
        if d in top_set or os.path.dirname(d) == d:
            break
        d = os.path.dirname(d)
    return out


def snake(s):
    return re.sub(r"^[^A-Za-z0-9]+", "", s).replace("-", "_")


def suggest(f, reach, top_set):
    f = Path(f)
    d = f.parent.parent
    while True:
        m = resolve(d, "🦀️.rs")
        if m is not None and str(m) in reach:
            rel = Path(os.path.relpath(f, d)).as_posix()
            depth = rel.count("/")
            return str(m.relative_to(REPO)), rel, snake(rel.split("/")[0]), depth
        if str(d) in top_set or d.parent == d:
            return None
        d = d.parent


def main():
    tops = [str(p) for p in REPO.iterdir() if p.is_dir() and (
        key(p.name).endswith("framework") or key(p.name).endswith("semio-tech") or key(p.name) == key("✏️s"))]
    top_set = set(tops)
    manifest_dirs, rs = [], []
    for top in tops:
        for dp, dns, fns in os.walk(top):
            dns[:] = [d for d in dns if not (d in IGNORED or key(d).endswith("tickets"))]
            if "Cargo.toml" in fns:
                manifest_dirs.append(dp)
            rs.extend(os.path.join(dp, fn) for fn in fns if fn.endswith(".rs"))
    crates, pkg_dirs, excluded_targets = build_crates(manifest_dirs)
    scope_map = defaultdict(list)
    for i, c in enumerate(crates):
        for s in c["scopes"]:
            scope_map[s].append(i)
    reach, unresolved = reach_all([Path(r) for c in crates for r in c["roots"]])

    owned, unowned_unreached, excluded_files = [], 0, 0
    for f in rs:
        anc, nearer, owner = ancestors(f, top_set), [], None
        for a in anc:
            for ci in scope_map.get(a, ()):
                if all(p == crates[ci]["md"] for p in nearer):
                    owner = ci
                    break
            if owner is not None:
                break
            if a in pkg_dirs:
                nearer.append(a)
        if owner is None:
            if f not in reach:
                unowned_unreached += 1
            continue
        c = crates[owner]
        rel_md = Path(os.path.relpath(f, c["md"])).parts[0]
        if (Path(f).name == "build.rs" and os.path.dirname(f) == c["md"]) or rel_md in ("tests", "benches", "examples") or f in excluded_targets:
            excluded_files += 1
            continue
        owned.append((f, owner))

    orphans = [(f, o) for f, o in owned if f not in reach]
    self_checks = []
    for rel in CHECK:
        f = resolve(REPO, rel)
        if f is None:
            self_checks.append((rel, "file not found", None))
            continue
        self_checks.append((rel, "reachable" if str(f) in reach else "ORPHAN", reach.get(str(f))))

    items = {f: top_items(f) for f, _ in orphans}
    names = sorted({n for v in items.values() for _, n in v})
    idents = {re.sub(r"-", "_", c["name"]) for c in crates}
    hits, file_info = word_hits(names, idents, rs, {f for f, _ in orphans}) if names else ({}, {})
    rows = []
    for f, o in orphans:
        ident = re.sub(r"-", "_", crates[o]["name"])
        md = crates[o]["md"]
        live, strict = set(), set()
        for _, n in items[f]:
            for g in hits.get(n, {}).get("live", ()):
                if g == f:
                    continue
                live.add(g)
                idents_in, strict_names = file_info[g]
                if n in strict_names and (ident in idents_in or g.startswith(md + os.sep)):
                    strict.add(g)
        rows.append({
            "rel": os.path.relpath(f, REPO),
            "crate": crates[o]["name"],
            "manifest": os.path.relpath(crates[o]["manifest"], REPO),
            "items": items[f],
            "live": sorted(os.path.relpath(g, REPO) for g in live),
            "strict": sorted(os.path.relpath(g, REPO) for g in strict),
            "suggest": suggest(f, reach, top_set),
        })
    rows.sort(key=lambda r: (0 if r["strict"] else 1, -len(r["strict"]), -len(r["live"]), r["rel"]))
    with_live = sum(1 for r in rows if r["strict"])
    total_rs = len(rs)

    L = []
    L.append("# Orphaned Rust modules audit")
    L.append("")
    L.append("Generated by `orphan-audit.py` in this ticket. Read-only: no source file was touched and no git command was run.")
    L.append("")
    L.append("## Method")
    L.append("")
    L.append("- Scope: every `Cargo.toml` with `[package]` and a lib or bin target under the framework, semio-tech and plugin (`✏️s`) trees. Each crate's scope is its manifest directory plus the directory of its root file (`[lib] path` and `[[bin]]` paths, plus `src/main.rs` and `src/bin/*` autodiscovery).")
    L.append("- Reachability: BFS from all crate roots over `mod name;` and `#[path = \"…\"] mod name;`. `#[path]` resolves relative to the declaring file's directory (inside inline modules, relative to the inline module directory). Files named `🦀️.rs`, `mod.rs`, `lib.rs` or `main.rs`, and every `#[path]` target, own their folder. Files are reachable if declared anywhere, regardless of `cfg`.")
    L.append("- Ownership: a `.rs` file belongs to the deepest crate scope that contains it, unless a nearer package manifest (a nested crate) sits between the file and that scope. Excluded: `build.rs` at the manifest root, `tests/`, `benches/`, `examples/`, and explicit `[[test]]`, `[[bench]]`, `[[example]]` paths.")
    L.append("- Reference check: top-level `pub` items (depth 0) of each orphan were grepped as whole-word (`\\w+` token) matches in every `*.rs` file of the three source trees, excluding `.cache`, `node_modules`, `target`, `.git`, `.lake`, `.venv` and ticket folders (a grep -rw run over the whole repo did not finish within the runtime budget). Hits under `.🧬semio/` snapshot copies are not searched (outside the search trees). Word refs are textual whole-word matches. Use/path refs are the stricter subset: the referencing file contains `use … NAME` or `::NAME`, and either mentions the owning crate identifier (its package name in snake case) or lives inside the owning crate. Generic names such as `new`, `text`, `count` are excluded from this subset.")
    L.append("")
    L.append("## Counts")
    L.append("")
    L.append(f"- Target crates (lib or bin): {len(crates)}")
    L.append(f"- Crate root files missing on disk: {sum(len(c['missing']) for c in crates)}")
    L.append(f"- `.rs` files scanned under the three trees: {total_rs}")
    L.append(f"- Owned by a crate scope: {len(owned) + excluded_files}")
    L.append(f"- Excluded as build/tests/bench/example targets: {excluded_files}")
    L.append(f"- Owned and reachable: {len(owned) - len(orphans)}")
    L.append(f"- Orphans (owned, not reachable): {len(orphans)}")
    L.append(f"- Orphans with a `use` or `::name` reference from another live file (likely break compilation; name-based, so an upper bound): {with_live}")
    L.append(f"- Orphans with any word-level reference from another live file: {sum(1 for r in rows if r['live'])}")
    L.append(f"- Unowned, unreachable `.rs` files (outside any crate scope): {unowned_unreached}")
    L.append(f"- Declarations that did not resolve to a file: {len(unresolved)}")
    L.append("")
    L.append("## Self-checks")
    L.append("")
    for rel, status, by in self_checks:
        L.append(f"- `{rel}`: {status}" + (f", declared by `{os.path.relpath(by, REPO)}`" if by and by != "<crate root>" else (", crate root" if by == "<crate root>" else "")))
    L.append("")
    L.append("## Orphans (referenced elsewhere first)")
    L.append("")
    L.append("| # | Orphan file | Crate | Manifest | Top-level pub items | Use/path refs | Word refs | Suggested declaration |")
    L.append("|---|---|---|---|---|---|---|---|")
    for i, r in enumerate(rows, 1):
        pubs = ", ".join(f"{k} {n}" for k, n in r["items"][:8]) + (" …" if len(r["items"]) > 8 else "") if r["items"] else "none"
        strict = ", ".join(f"`{x}`" for x in r["strict"][:3]) + (f" (+{len(r['strict']) - 3})" if len(r["strict"]) > 3 else "") if r["strict"] else "0"
        if r["suggest"]:
            parent, rel, mod, depth = r["suggest"]
            sug = f"`{parent}`: `#[path = \"{rel}\"] mod {mod};`" + (f" (nearest reachable parent, {depth} intermediate folders)" if depth > 1 else "")
        else:
            sug = "no reachable parent found"
        L.append(f"| {i} | `{r['rel']}` | {r['crate']} | `{r['manifest']}` | {pubs} | {strict} | {len(r['live'])} | {sug} |")
    L.append("")
    L.append("## Unresolved declarations")
    L.append("")
    for f, name, pa in unresolved[:50]:
        L.append(f"- `{os.path.relpath(f, REPO)}`: `mod {name}` ({pa})")
    if len(unresolved) > 50:
        L.append(f"- … {len(unresolved) - 50} more")
    L.append("")
    REPORT.write_text("\n".join(L), encoding="utf-8")
    try:
        GENERATED.rmdir()
    except OSError:
        pass
    print(f"crates={len(crates)} rs={total_rs} owned={len(owned)} reachable_owned={len(owned) - len(orphans)} orphans={len(orphans)} orphans_with_live_refs={with_live} unresolved={len(unresolved)}")
    for rel, status, by in self_checks:
        print(f"self-check {status}: {rel}")
    print(f"report: {REPORT}")


if __name__ == "__main__":
    main()
