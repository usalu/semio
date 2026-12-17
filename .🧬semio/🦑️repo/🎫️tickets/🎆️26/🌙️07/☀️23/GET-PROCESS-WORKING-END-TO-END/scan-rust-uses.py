#!/usr/bin/env python3
"""Approximate scan for stale Rust `use` imports of workspace crates.

Read-only except for the report file written next to this script.
Run with: python3 -I scan-rust-uses.py

For every `use crate::path::{names}` / `pub use ...` in the scanned trees whose
first segment is a workspace crate (Cargo.toml [package] name, '-' -> '_'),
check that the imported name is defined or re-exported in that crate's lib
source tree. Findings are approximate; macro-generated and glob-re-exported
names are marked "uncertain".
"""
import datetime
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SKIP_DIRS = {"target", "node_modules", "units"}
SCAN_REL = [
    "✏️s/🔌️plugins/🏭️process",
    "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin",
]
REPORT_NAME = "rust-stale-uses-2026-12-15.md"

PUB_DEF = re.compile(
    r'(?<![\w])pub\s+(?:(?:async|unsafe|const|extern(?:\s+"[^"]*")?)\s+)*'
    r'(?:fn|struct|enum|trait|type|const|static|mod|union)\s+(\w+)'
)
ANY_DEF = re.compile(r'(?<![\w])(?:fn|struct|enum|trait|type|const|static|mod|union)\s+(\w+)')
MACRO_DEF = re.compile(r'macro_rules!\s*(\w+)')
USE_STMT = re.compile(r'(?m)^[ \t]*((?:pub\s*(?:\([^)]*\))?\s+)?)use\s+([^;]+);')


def manifest_info(path):
    """Return {'sections': set, 'package': name or None, 'lib': path or None}.

    Minimal line-based reader (stdlib tomllib needs Python 3.11+; this runs on 3.9).
    Only handles `key = "value"` lines inside [package] and [lib].
    """
    info = {"sections": set(), "package": None, "lib": None}
    section = ""
    for raw in read(path).splitlines():
        line = raw.strip()
        m = re.match(r"^\[\s*([^\]]+?)\s*\]", line)
        if m:
            section = m.group(1)
            info["sections"].add(section)
            continue
        m = re.match(r'^(name|path)\s*=\s*"([^"]*)"', line)
        if not m:
            continue
        if section == "package" and m.group(1) == "name":
            info["package"] = m.group(2)
        elif section == "lib" and m.group(1) == "path":
            info["lib"] = m.group(2)
    return info


def find_root():
    d = HERE
    while True:
        p = os.path.join(d, "Cargo.toml")
        if os.path.isfile(p):
            try:
                if "workspace" in manifest_info(p)["sections"]:
                    return d
            except OSError:
                pass
        parent = os.path.dirname(d)
        if parent == d:
            sys.exit("workspace root (Cargo.toml with [workspace]) not found")
        d = parent


def walk(top):
    for dirpath, dirnames, filenames in os.walk(top):
        dirnames[:] = [
            d for d in dirnames
            if not d.startswith(".") and d not in SKIP_DIRS
            and not os.path.islink(os.path.join(dirpath, d))
        ]
        yield dirpath, filenames


def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return f.read()


def strip_comments(text):
    return re.sub(r"//[^\n]*", "", text)


def load_crates(root):
    crates = {}
    for dirpath, filenames in walk(root):
        if "Cargo.toml" not in filenames:
            continue
        try:
            info = manifest_info(os.path.join(dirpath, "Cargo.toml"))
        except OSError:
            continue
        if not info["package"]:
            continue
        if info["lib"]:
            lib_file = os.path.normpath(os.path.join(dirpath, info["lib"]))
        else:
            lib_file = os.path.join(dirpath, "src", "lib.rs")
        if not os.path.isfile(lib_file):
            continue  # bin-only package: its name cannot be imported
        name = info["package"]
        key = name.replace("-", "_")
        crates.setdefault(key, []).append(
            {"dir": dirpath, "src": os.path.dirname(lib_file), "lib": lib_file,
             "name": name, "index": None}
        )
    return crates


PATH_ATTR = re.compile(r'#\[\s*path\s*=\s*"([^"]+)"\s*\]')


class CrateIndex:
    def __init__(self, src_dir, lib_file):
        self.pub = set()
        self.anydef = set()
        self.reexp = set()
        self.aliases = set()  # `pub use <path> as NAME;`
        self.macro_names = set()
        self.macros = False
        self.glob_reexport = False
        # Files of the crate: everything under the lib's dir, plus targets of
        # #[path = "..."] module attributes (which may point outside that dir).
        queue = [lib_file]
        for dirpath, filenames in walk(src_dir):
            queue += [os.path.join(dirpath, fn) for fn in filenames if fn.endswith(".rs")]
        seen = set()
        while queue:
            path = os.path.normpath(queue.pop())
            if path in seen or not os.path.isfile(path):
                continue
            seen.add(path)
            text = strip_comments(read(path))
            for rel in PATH_ATTR.findall(text):
                queue.append(os.path.join(os.path.dirname(path), rel))
            self.pub.update(PUB_DEF.findall(text))
            self.anydef.update(ANY_DEF.findall(text))
            mac = MACRO_DEF.findall(text)
            if mac:
                self.macros = True
                self.macro_names.update(mac)
            for m in USE_STMT.finditer(text):
                vis, body = m.group(1).strip(), m.group(2)
                if not vis.startswith("pub") or re.match(r"pub\s*\(", vis):
                    continue  # private or pub(crate)-style: not externally visible
                if "*" in body:
                    self.glob_reexport = True
                self.reexp.update(re.findall(r"\w+", body))
                alias = re.search(r"\bas\s+(\w+)\s*$", body.strip())
                if alias:
                    self.aliases.add(alias.group(1))


def split_top(s):
    parts, depth, cur = [], 0, []
    for ch in s:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
        if ch == "," and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    parts.append("".join(cur))
    return parts


def expand(prefix, body):
    out = []
    for item in split_top(body):
        item = item.strip()
        if not item:
            continue
        if "{" in item:
            i = item.index("{")
            head = [s.strip() for s in item[:i].split("::") if s.strip()]
            inner = item[i + 1:item.rindex("}")]
            out += expand(prefix + head, inner)
        else:
            item = re.split(r"\s+as\s+", item)[0].strip()
            segs = [s.strip() for s in item.split("::") if s.strip()]
            full = prefix + segs
            if full and full[-1] == "self":
                full = full[:-1]
            if full:
                out.append(full)
    return out


def use_paths(body):
    body = re.sub(r"\s+", " ", body).strip().lstrip(":").strip()
    m = re.match(r"(\w+)\s*::\s*(.*)", body, re.S)
    if not m:
        return None, []
    return m.group(1), expand([], m.group(2))


def choose(cands, path):
    best = None
    for c in cands:
        if path.startswith(c["dir"] + os.sep) and (best is None or len(c["dir"]) > len(best["dir"])):
            best = c
    return best or cands[0]


def classify(idx, segs):
    name = segs[-1]
    parent = segs[-2] if len(segs) >= 2 else None
    if name in idx.pub or name in idx.reexp or name in idx.macro_names:
        return None
    unc = idx.macros or idx.glob_reexport
    for seg in segs[:-1]:
        if seg not in idx.anydef and seg not in idx.reexp and seg not in ("crate", "super", "self"):
            return ("uncertain" if unc else "missing-module", f"module segment `{seg}` not found")
    if parent and parent in idx.aliases and parent not in idx.anydef:
        return ("uncertain", "parent is a `pub use <crate> as ALIAS` re-export (not followed)")
    if name in idx.anydef:
        return ("not-pub", "defined in crate but not `pub` (or only `pub(crate)`)")
    if parent and parent[:1].isupper():
        return ("uncertain", "last segment after a type: probably an enum variant or assoc item")
    if unc:
        return ("uncertain", "crate has macro_rules! or glob re-export")
    return ("missing", "no definition or re-export found in crate source")


def main():
    root = find_root()
    scan_dirs = [os.path.join(root, r) for r in SCAN_REL]
    for d in scan_dirs:
        if not os.path.isdir(d):
            sys.exit(f"scan dir missing: {d}")

    crates = load_crates(root)
    findings = []
    files_seen = 0
    uses_checked = 0

    for top in scan_dirs:
        for dirpath, filenames in walk(top):
            for fn in filenames:
                if not fn.endswith(".rs"):
                    continue
                path = os.path.join(dirpath, fn)
                files_seen += 1
                text = strip_comments(read(path))
                for m in USE_STMT.finditer(text):
                    vis, body = m.group(1).strip(), m.group(2)
                    head, paths = use_paths(body)
                    if head not in crates:
                        continue
                    cand = choose(crates[head], path)
                    if cand["index"] is None:
                        cand["index"] = CrateIndex(cand["src"], cand["lib"])
                    idx = cand["index"]
                    line = text.count("\n", 0, m.start()) + 1
                    rel = os.path.relpath(path, root)
                    in_tests = "/tests/" in rel or "/test/" in rel
                    for segs in paths:
                        if segs[-1] == "*":
                            continue
                        uses_checked += 1
                        res = classify(idx, segs)
                        if res is None:
                            continue
                        status, reason = res
                        if in_tests and status != "not-pub":
                            status = "uncertain"
                        findings.append({
                            "mtime": os.path.getmtime(path),
                            "file": rel,
                            "line": line,
                            "vis": vis or "use",
                            "crate": cand["name"],
                            "path": "::".join([head] + segs),
                            "name": segs[-1],
                            "status": status,
                            "reason": reason,
                        })

    findings.sort(key=lambda f: (f["status"] == "uncertain", -f["mtime"]))
    likely = [f for f in findings if f["status"] != "uncertain"]
    unsure = [f for f in findings if f["status"] == "uncertain"]

    def fmt(ts):
        return datetime.datetime.fromtimestamp(ts).strftime("%Y-%m-%d %H:%M")

    def table(rows):
        if not rows:
            return ["_none_", ""]
        out = ["| modified | file:line | vis | use path | name | status | note |",
               "|---|---|---|---|---|---|---|"]
        for f in rows:
            out.append("| {} | `{}:{}` | {} | `{}` | `{}` | {} | {} |".format(
                fmt(f["mtime"]), f["file"].replace("|", "\\|"), f["line"], f["vis"],
                f["path"].replace("|", "\\|"), f["name"], f["status"], f["reason"]))
        out.append("")
        return out

    lines = [
        "# Rust stale-use scan (process plugin + plugin modules)",
        "",
        f"Generated {datetime.date.today().isoformat()} by `scan-rust-uses.py` (read-only, no compile).",
        "",
        f"- Rust files scanned: {files_seen}",
        f"- Workspace crate names mapped: {len(crates)}",
        f"- Imported names checked: {uses_checked}",
        f"- Likely real (missing / missing-module / not-pub): {len(likely)}",
        f"- Uncertain (macros, enum variants, glob re-exports, tests): {len(unsure)}",
        "",
        "Approximate: definitions are matched by regex in each crate's lib source tree, not by a",
        "real name resolver. Methods, trait imports, and trait method calls are not checked.",
        "",
        "## Likely real",
        "",
    ]
    lines += table(likely)
    lines += ["## Uncertain", ""]
    lines += table(unsure)

    report = os.path.join(HERE, REPORT_NAME)
    with open(report, "w", encoding="utf-8") as f:
        f.write("\n".join(lines))

    print(f"files={files_seen} crates={len(crates)} checked={uses_checked} "
          f"likely={len(likely)} uncertain={len(unsure)}")
    print(f"report={report}")
    for f in likely[:15]:
        print(f"LIKELY {fmt(f['mtime'])} {f['file']}:{f['line']} {f['path']} [{f['status']}]")


if __name__ == "__main__":
    main()
