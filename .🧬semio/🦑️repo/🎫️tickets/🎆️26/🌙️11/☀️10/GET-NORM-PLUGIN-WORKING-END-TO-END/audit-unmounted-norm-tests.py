#!/usr/bin/env python3
"""🔎️ Read-only audit: find Rust test files under 🧪️tests folders of the norm plugin that no crate compiles."""
import os
import re
import sys
import unicodedata

ROOT = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm"
TICKET = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
OUT = os.path.join(TICKET, "unmounted-norm-tests-2026-11-29.md")
EXAMPLE = os.path.join(ROOT, "🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs")
SKIP_DIRS = {"target", "node_modules", ".cache"}
PATH_ATTR_RE = re.compile(r'#\[\s*path\s*=\s*"([^"]+)"\s*\]')
ATTR_MOD_RE = re.compile(r'((?:#\[[^\]\n]*\]\s*)*)((?:pub(?:\s*\([^)]*\))?\s+)?mod\s+(\w+)\s*;)')
INLINE_MOD_RE = re.compile(r'((?:#\[[^\]\n]*\]\s*)*)(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+(\w+)\s*\{')
INCLUDE_RE = re.compile(r'include!\s*\(\s*"([^"]+)"\s*\)')
CARGO_HEADER_RE = re.compile(r'^\s*\[\[?\s*([\w.-]+)\s*\]\]?\s*$')
CARGO_PATH_RE = re.compile(r'^\s*path\s*=\s*"([^"]+)"')
TARGET_SECTIONS = {"lib", "bin", "test", "bench", "example"}


def nfc(s):
    return unicodedata.normalize("NFC", s)


def key(p):
    return nfc(os.path.normpath(os.path.abspath(p)))


def strip_vs(s):
    return s.replace("️", "")


def rel(p):
    return os.path.relpath(p, ROOT).replace(os.sep, "/")


def clean(src):
    src = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), src, flags=re.S)
    return "\n".join("" if ln.lstrip().startswith("//") else ln for ln in src.split("\n"))


def inline_spans(src):
    spans = []
    for m in INLINE_MOD_RE.finditer(src):
        pm = PATH_ATTR_RE.search(m.group(1))
        seg = pm.group(1) if pm else m.group(2)
        start = m.end() - 1
        depth, i = 0, start
        while i < len(src):
            if src[i] == "{":
                depth += 1
            elif src[i] == "}":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        spans.append((seg, start, i))
    return spans


def inline_names(spans, pos):
    return [n for n, s, e in spans if s < pos < e]


def child_base(path, modrs):
    if modrs:
        return os.path.dirname(path)
    stem = os.path.splitext(os.path.basename(path))[0]
    return os.path.join(os.path.dirname(path), stem)


def cargo_roots(cargo_path):
    base = os.path.dirname(cargo_path)
    text = open(cargo_path, encoding="utf-8").read()
    roots, section = [], None
    for line in text.splitlines():
        h = CARGO_HEADER_RE.match(line)
        if h:
            section = h.group(1)
            continue
        if section in TARGET_SECTIONS:
            p = CARGO_PATH_RE.match(line)
            if p:
                roots.append(("explicit", os.path.normpath(os.path.join(base, p.group(1)))))
    if re.search(r"^\[package\]", text, re.M):
        auto = [os.path.join(base, "build.rs"), os.path.join(base, "src", "lib.rs"), os.path.join(base, "src", "main.rs")]
        for sub in ("src/bin", "tests", "examples", "benches"):
            d = os.path.join(base, *sub.split("/"))
            if os.path.isdir(d):
                for n in sorted(os.listdir(d)):
                    full = os.path.join(d, n)
                    if n.endswith(".rs"):
                        auto.append(full)
                    elif os.path.isfile(os.path.join(full, "main.rs")):
                        auto.append(os.path.join(full, "main.rs"))
        roots += [("auto", os.path.normpath(a)) for a in auto]
    out = []
    for kind, p in roots:
        if os.path.isdir(p):
            p = os.path.join(p, "main.rs")
        if os.path.isfile(p):
            out.append((kind, os.path.normpath(p)))
    return out


def test_owner(p):
    parts = os.path.relpath(p, ROOT).split(os.sep)
    for i, part in enumerate(parts[:-1]):
        if strip_vs(part).endswith("tests"):
            return os.sep.join(parts[:i]), parts[i + 1:]
    return None


def main():
    rs_files, cargo_files = {}, []
    for dp, dn, fn in os.walk(ROOT):
        dn[:] = [d for d in dn if d not in SKIP_DIRS]
        for f in fn:
            p = os.path.join(dp, f)
            if f.endswith(".rs"):
                rs_files[key(p)] = p
            elif f == "Cargo.toml":
                cargo_files.append(p)

    reach = {}
    work = []
    edges = []
    includes = []
    missing = []
    inline_decls = 0

    def mark(p, modrs):
        k = key(p)
        if k not in reach:
            reach[k] = {"path": p, "mounts": []}
            work.append((p, modrs))
        return k

    roots = []
    for cf in sorted(cargo_files):
        roots += cargo_roots(cf)
    for kind, r in roots:
        mark(r, True)

    while work:
        path, modrs = work.pop()
        src = clean(open(path, encoding="utf-8").read())
        spans = inline_spans(src)
        cb = child_base(path, modrs)
        for m in ATTR_MOD_RE.finditer(src):
            attrs, name = m.group(1), m.group(3)
            pm = PATH_ATTR_RE.search(attrs)
            names = inline_names(spans, m.start(2))
            if names:
                inline_decls += 1
            line = src.count("\n", 0, m.start()) + 1
            if pm:
                pstr = pm.group(1)
                base = os.path.join(cb, *names) if names else os.path.dirname(path)
                cands = [os.path.normpath(os.path.join(base, pstr))]
                loaded_modrs = True
            else:
                pstr = None
                base = os.path.join(cb, *names) if names else cb
                cands = [os.path.join(base, name + ".rs"), os.path.join(base, name, "mod.rs")]
            hit = [c for c in cands if os.path.isfile(c)]
            edge = {"src": path, "line": line, "text": m.group(0).strip(), "pstr": pstr, "name": name, "target": None}
            if not hit:
                missing.append(edge)
                continue
            target = hit[0]
            edge["target"] = target
            edges.append(edge)
            tmodrs = True if pm else os.path.basename(target) == "mod.rs"
            k = mark(target, tmodrs)
            reach[k]["mounts"].append(edge)
        for im in INCLUDE_RE.finditer(src):
            target = os.path.normpath(os.path.join(os.path.dirname(path), im.group(1)))
            if os.path.isfile(target):
                edge = {"src": path, "line": src.count("\n", 0, im.start()) + 1, "text": im.group(0), "pstr": im.group(1), "name": "include!", "target": target}
                includes.append(edge)
                k = mark(target, modrs)
                reach[k]["mounts"].append(edge)

    refs_any = {}
    for k, p in rs_files.items():
        src = clean(open(p, encoding="utf-8").read())
        for pm in PATH_ATTR_RE.finditer(src):
            t = os.path.normpath(os.path.join(os.path.dirname(p), pm.group(1)))
            refs_any.setdefault(key(t), []).append(p)

    tests = {}
    for k, p in rs_files.items():
        own = test_owner(p)
        if own is not None:
            tests[k] = (p, own[0], "/".join(own[1]))

    dead = [(k, v) for k, v in tests.items() if k not in reach]
    dead.sort(key=lambda kv: kv[1][0])
    mounted_tests = [(k, v) for k, v in tests.items() if k in reach]

    self_check = key(EXAMPLE) in dict(dead)
    example_analog = [k for k in reach if k.endswith("🧬️mutations/🧪️tests/🔬️kinds-catalog/🦀️.rs")]

    lines = []
    w = lines.append
    w("# Unmounted norm test files")
    w("")
    w("Read-only audit generated by `audit-unmounted-norm-tests.py` (2026-11-29). Root: `✏️s/🔌️plugins/📕️norm`, excluding `target/`, `node_modules/`, `.cache/`.")
    w("")
    w("A test file is a `*.rs` under a `🧪️tests` folder. It counts as compiled when a crate root reaches it through Cargo targets (`[lib]`, `[[bin]]`, `[[test]]`, `[[bench]]`, `[[example]]` plus auto-discovered targets), a `#[path]` attribute, or a `mod x;` chain.")
    w("")
    w("## Summary")
    w("")
    w(f"- Rust files: {len(rs_files)}")
    w(f"- Cargo.toml files: {len(cargo_files)}")
    w(f"- Crate root entries (Cargo targets): {len(roots)}")
    w(f"- Test files under `🧪️tests`: {len(tests)}")
    w(f"- Compiled test files: {len(mounted_tests)}")
    w(f"- Dead test files: {len(dead)}")
    w(f"- Unresolved `mod`/`#[path]` declarations: {len(missing)}")
    w(f"- Declarations inside inline modules (path resolved with inline nesting): {inline_decls}")
    w(f"- Validation: known example `🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` reported dead: {'yes' if self_check else 'NO'}; sibling `🔬️kinds-catalog` mounted from `🧬️mutations/🦀️.rs`: {'yes' if example_analog else 'NO'}")
    w("")
    if includes:
        w(f"- Compiled through `include!` (counted as compiled): {len(includes)}")
    if missing:
        w("## Unresolved declarations")
        w("")
        for e in missing:
            w(f"- `{rel(e['src'])}:{e['line']}` `{e['pstr'] or e['name']}` does not resolve")
        w("")

    w("## Dead files by family")
    w("")
    groups = {}
    for k, (p, owner, sub) in dead:
        groups.setdefault(owner, []).append((p, sub))
    for owner in sorted(groups):
        w(f"### `{owner}`")
        w("")
        owner_dir = os.path.join(ROOT, owner)
        mount_file = None
        for cand in ("🦀️.rs", "mod.rs"):
            if key(os.path.join(owner_dir, cand)) in rs_files:
                mount_file = os.path.join(owner_dir, cand)
                break
        for p, sub in sorted(groups[owner]):
            subparts = sub.split("/")
            folder = strip_vs(subparts[0]) if len(subparts) > 1 else ""
            ident = re.sub(r"[^A-Za-z0-9-]+", "", folder).replace("-", "_").lower()
            if not ident:
                ident = re.sub(r"[^A-Za-z0-9-]+", "", strip_vs(os.path.basename(owner_dir))).replace("-", "_").lower() or "norm"
            name = ident + "_tests"
            mf_text = clean(open(mount_file, encoding="utf-8").read()) if mount_file else ""
            if re.search(r"\bmod\s+" + re.escape(name) + r"\s*;", mf_text):
                name = re.sub(r"[^A-Za-z0-9_]+", "", strip_vs(os.path.basename(owner_dir))).replace("-", "_").lower() + "_" + name
            pstr = os.path.relpath(p, os.path.dirname(mount_file)).replace(os.sep, "/") if mount_file else None
            w(f"- `{rel(p)}`")
            w(f"  - Suggested mount file: `{rel(mount_file) if mount_file else 'none (no 🦀️.rs or mod.rs in owner folder)'}`" + (f" (reachable: {'yes' if key(mount_file) in reach else 'NO'})" if mount_file else ""))
            if pstr:
                w("  - Suggested mount:")
                w("")
                w("    ```rust")
                w("    #[cfg(test)]")
                w(f'    #[path = "{pstr}"]')
                w(f"    mod {name};")
                w("    ```")
            analogs = [(k, v) for k, v in mounted_tests if v[2] == sub and k != key(p)]
            if not analogs and len(subparts) > 1:
                analogs = [(k, v) for k, v in mounted_tests if v[2].split("/")[0] == subparts[0] and k != key(p)]
            common = lambda a: len(os.path.commonprefix([a[1][1].split(os.sep), owner.split(os.sep)]))
            analogs.sort(key=lambda kv: -common(kv))
            for k, v in analogs[:2]:
                e = reach[k]["mounts"][0] if reach[k]["mounts"] else None
                if not e:
                    continue
                w(f"  - Analogous mounted file: `{rel(v[0])}`")
                w(f"    - Mounted in `{rel(e['src'])}` line {e['line']}:")
                w("")
                w("      ```rust")
                for ln in e["text"].split("\n"):
                    w("      " + ln.strip())
                w("      ```")
            if key(p) in refs_any:
                w(f"  - Referenced only from: " + ", ".join(f"`{rel(x)}`" for x in refs_any[key(p)]))
        w("")

    with open(OUT, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")

    print(f"rust={len(rs_files)} tests={len(tests)} compiled={len(mounted_tests)} dead={len(dead)} unresolved={len(missing)}")
    print(f"example_dead={self_check} analog_found={bool(example_analog)}")
    print(f"wrote {OUT}")
    return 0 if self_check else 1


if __name__ == "__main__":
    sys.exit(main())
