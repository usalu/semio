#!/usr/bin/env python3
"""🧱 Audit Rust crates against their declared source boundary (maxSourceBytes / maxSourceFiles) before the compiler runs."""

import os
import re
import sys

SKIP_MARKERS = ("🏅️standards", "🔮️oracles", "👽️guest", "target", ".cache", "node_modules")
THRESHOLD = 0.9
ROOT_NAMES = {"🦀️.rs", "mod.rs", "lib.rs", "main.rs"}
MOD_RE = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(?:r#)?([A-Za-z_]\w*)\s*;")
ATTR_RE = re.compile(r"^\s*#!?\[(.*)\]\s*$")
PATH_RE = re.compile(r'path\s*=\s*"([^"]+)"')
TEST_RE = re.compile(r"cfg\(\s*test\s*\)")
INCLUDE_RE = re.compile(r'include_(?:str|bytes)!\s*\(\s*"([^"]+)"\s*\)')
BLOCK_COMMENT_RE = re.compile(r"/\*.*?\*/", re.S)


def find_root():
    here = os.path.abspath(os.path.dirname(__file__))
    cur = here
    while True:
        if os.path.isdir(os.path.join(cur, ".🧬semio")):
            return cur
        parent = os.path.dirname(cur)
        if parent == cur:
            return here
        cur = parent


def is_skipped(path):
    return any(marker in path for marker in SKIP_MARKERS)


def read_sections(text):
    sections = {}
    current = ""
    sections[current] = {}
    for raw in text.splitlines():
        line = raw.strip()
        if line.startswith("[") and line.endswith("]"):
            current = line.strip("[]").strip()
            sections.setdefault(current, {})
            continue
        m = re.match(r'^([A-Za-z0-9_-]+)\s*=\s*(.+?)\s*$', line)
        if m:
            value = m.group(2)
            q = re.match(r'^"(.*)"$', value)
            sections[current][m.group(1)] = q.group(1) if q else value
    return sections


def find_manifests(root):
    found = []
    framework = os.path.join(root, "🧰️framework")
    for dirpath, dirnames, filenames in os.walk(framework):
        dirnames[:] = [d for d in dirnames if not is_skipped(d)]
        if "Cargo.toml" not in filenames:
            continue
        full = os.path.join(dirpath, "Cargo.toml")
        rel = os.path.relpath(full, root)
        if is_skipped(rel) or not rel.endswith(os.path.join("📦️packages", "🦀️rust", "Cargo.toml")):
            continue
        found.append(full)
    return sorted(found)


def read_text(path):
    with open(path, "rb") as fh:
        raw = fh.read()
    return raw, raw.decode("utf-8", errors="replace")


def strip_comments(text):
    text = BLOCK_COMMENT_RE.sub("", text)
    return "\n".join("" if ln.lstrip().startswith("//") else ln for ln in text.splitlines())


def walk(lib_root, include_tests):
    sizes = {}
    missing = []
    stack = [lib_root]
    while stack:
        path = stack.pop()
        if path in sizes:
            continue
        try:
            raw, text = read_text(path)
        except OSError:
            missing.append((path, "unreadable"))
            continue
        sizes[path] = len(raw)
        base = os.path.dirname(path)
        modrs = os.path.basename(path) in ROOT_NAMES
        stem = os.path.splitext(os.path.basename(path))[0]
        code = strip_comments(text)
        pending = []
        for line in code.splitlines():
            if not line.strip():
                continue
            attr = ATTR_RE.match(line)
            if attr:
                pending.append(attr.group(1))
                continue
            mod = MOD_RE.match(line)
            if not mod:
                pending = []
                continue
            name = mod.group(1)
            attrs = pending
            pending = []
            is_test = any(TEST_RE.search(a) for a in attrs)
            if is_test and not include_tests:
                continue
            explicit = next((PATH_RE.search(a).group(1) for a in attrs if PATH_RE.search(a)), None)
            if explicit:
                candidates = [os.path.normpath(os.path.join(base, explicit))]
            else:
                d = base if modrs else os.path.join(base, stem)
                candidates = [os.path.join(d, name + ".rs"), os.path.join(d, name, "mod.rs")]
            chosen = next((c for c in candidates if os.path.isfile(c)), None)
            if chosen is None:
                missing.append((path, "mod " + name))
            else:
                stack.append(chosen)
        for inc in INCLUDE_RE.finditer(code):
            target = os.path.normpath(os.path.join(base, inc.group(1)))
            if os.path.isfile(target):
                sizes.setdefault(target, os.path.getsize(target))
            else:
                missing.append((path, "include " + inc.group(1)))
    return sizes, missing


def audit_crate(manifest, root):
    text = read_text(manifest)[1]
    sections = read_sections(text)
    boundary = sections.get("package.metadata.semio.rust-source-boundary")
    if not boundary or "maxSourceBytes" not in boundary:
        return None
    crate_dir = os.path.dirname(manifest)
    name = sections.get("package", {}).get("name", "?")
    max_bytes = int(boundary["maxSourceBytes"])
    max_files = int(boundary["maxSourceFiles"])
    lib_path = sections.get("lib", {}).get("path", "src/lib.rs")
    lib_root = os.path.normpath(os.path.join(crate_dir, lib_path))
    if not os.path.isfile(lib_root):
        return {"name": name, "manifest": os.path.relpath(manifest, root), "error": "missing lib root " + lib_path}
    full, full_missing = walk(lib_root, True)
    lib, lib_missing = walk(lib_root, False)
    full_bytes = sum(full.values())
    lib_bytes = sum(lib.values())
    bytes_ratio = lib_bytes / max_bytes
    files_ratio = len(lib) / max_files
    tops = sorted(full.items(), key=lambda kv: kv[1], reverse=True)[:3]
    top_rows = []
    for p, size in tops:
        top_rows.append({
            "path": os.path.relpath(p, root),
            "bytes": size,
            "test_only": p not in lib,
        })
    return {
        "name": name,
        "manifest": os.path.relpath(manifest, root),
        "max_bytes": max_bytes,
        "max_files": max_files,
        "files_full": len(full),
        "bytes_full": full_bytes,
        "files_lib": len(lib),
        "bytes_lib": lib_bytes,
        "bytes_ratio": bytes_ratio,
        "files_ratio": files_ratio,
        "flagged": bytes_ratio >= THRESHOLD or files_ratio >= THRESHOLD,
        "over": bytes_ratio > 1 or files_ratio > 1,
        "test_over": full_bytes > max_bytes or len(full) > max_files,
        "top": top_rows,
        "missing": [f"{os.path.relpath(a, root)}: {b}" for a, b in (full_missing + lib_missing)],
    }


def fmt_row(r):
    flag = "FLAG" if r["flagged"] else "ok"
    return (
        f"{flag:4} {r['bytes_ratio'] * 100:6.1f}% {r['name']}\n"
        f"      manifest: {r['manifest']}\n"
        f"      files: {r['files_lib']}/{r['max_files']} lib, {r['files_full']}/{r['max_files']} with tests\n"
        f"      bytes: {r['bytes_lib']}/{r['max_bytes']} lib, {r['bytes_full']}/{r['max_bytes']} with tests\n"
        + "".join(
            f"      top: {t['bytes']} {t['path']}{' [test-only]' if t['test_only'] else ''}\n"
            for t in r["top"]
        )
        + ("      note: exceeds boundary only with cfg(test) modules\n" if r["test_over"] and not r["over"] else "")
        + "".join(f"      missing: {m}\n" for m in r["missing"][:5])
    )


def main():
    root = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else find_root()
    rows = []
    for manifest in find_manifests(root):
        try:
            res = audit_crate(manifest, root)
        except (OSError, ValueError) as exc:
            res = {"name": "?", "manifest": os.path.relpath(manifest, root), "error": str(exc)}
        if res is not None:
            rows.append(res)
    errors = [r for r in rows if "error" in r]
    ok_rows = sorted((r for r in rows if "error" not in r), key=lambda r: r["bytes_ratio"], reverse=True)
    print(f"crates with boundary: {len(rows)}  flagged (>=90% of lib build): {sum(1 for r in ok_rows if r['flagged'])}  over (lib build): {sum(1 for r in ok_rows if r['over'])}")
    for r in ok_rows:
        print(fmt_row(r))
    for r in errors:
        print(f"ERR  {r['name']}\n      manifest: {r['manifest']}\n      {r['error']}\n")


if __name__ == "__main__":
    main()
