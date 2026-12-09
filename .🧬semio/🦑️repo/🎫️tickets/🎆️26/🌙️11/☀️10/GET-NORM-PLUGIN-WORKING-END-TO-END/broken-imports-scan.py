#!/usr/bin/env python3
"""🔎 Read-only scan for TS/JS relative imports and Rust path/include macros whose targets do not exist.

Writes broken-imports-2026-12-08.md next to this script. Stdlib only, run with python3 -I.
"""

import datetime
import os
import re
import sys

ROOT = "/Users/ueli/Documents/semio"
TICKET_DIR = os.path.dirname(os.path.abspath(__file__))
REPORT_PATH = os.path.join(TICKET_DIR, "broken-imports-2026-12-08.md")
EXCLUDED_DIRS = {".cache", "node_modules", ".\U0001F9EC" + "semio", "target", ".git"}
JS_EXTS = (".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs")
EXPLICIT_EXTS = JS_EXTS + (".json",)
TS_SIBLINGS = {".js": (".ts", ".tsx"), ".jsx": (".tsx",), ".mjs": (".mts",), ".cjs": (".cts",)}
EXTENSIONLESS = ("{}.ts", "{}.mts", "{}.js", "{}.mjs", "{}.tsx", "{}.json", "{}/index.ts", "{}/\U0001F7E6\uFE0F.ts")
JS_PATTERNS = (
    re.compile(r"(?<![\w.$])(?:import|export)\s+(?:type\s+)?[\w\s{},*$]*?\bfrom\s*(['\"])(\.{1,2}/[^'\"\n]*)\1"),
    re.compile(r"(?<![\w.$])import\s*(['\"])(\.{1,2}/[^'\"\n]*)\1"),
    re.compile(r"(?<![\w.$])import\s*\(\s*(['\"])(\.{1,2}/[^'\"\n]*)\1"),
)
PATH_ATTR = re.compile(r'#\s*\[\s*path\s*=\s*"([^"\n]+)"\s*\]')
MOD_DECL = re.compile(
    r'(?:#\s*\[\s*path\s*=\s*"([^"\n]+)"\s*\]\s*)?(?:#\s*\[[^\]\n]*\]\s*)*(?:pub(?:\s*\([^)\n]*\))?\s+)?\bmod\s+\w+\s*([{;])'
)
INCLUDE = re.compile(r'(?<!\w)(include_str|include_bytes|include)!\s*[\(\[\{]\s*"([^"\n]+)"\s*[\)\]\}]')
RAW_START = re.compile(r'r(#*)"')
CHAR_LIT = re.compile(r"'(?:\\[^']*|[^\\'\n])'")


def paint(lab, out, a, b, label):
    for k in range(a, b):
        lab[k] = label
        if label == "k" and out[k] != "\n":
            out[k] = " "


def lex_js(src):
    n = len(src)
    lab = ["c"] * n
    out = list(src)
    modes = [["top", 0]]
    i = 0
    while i < n:
        mode = modes[-1]
        ch = src[i]
        if mode[0] == "tpl":
            if ch == "\\":
                paint(lab, out, i, min(i + 2, n), "t")
                i += 2
            elif ch == "`":
                paint(lab, out, i, i + 1, "t")
                modes.pop()
                i += 1
            elif src.startswith("${", i):
                paint(lab, out, i, i + 2, "t")
                modes.append(["interp", 0])
                i += 2
            else:
                paint(lab, out, i, i + 1, "t")
                i += 1
            continue
        if src.startswith("//", i):
            j = src.find("\n", i)
            j = n if j < 0 else j
            paint(lab, out, i, j, "k")
            i = j
        elif src.startswith("/*", i):
            j = src.find("*/", i + 2)
            j = n if j < 0 else j + 2
            paint(lab, out, i, j, "k")
            i = j
        elif ch in "\"'":
            j = i + 1
            while j < n and src[j] != ch and src[j] != "\n":
                j += 2 if src[j] == "\\" else 1
            j = min(j + 1, n)
            paint(lab, out, i, j, "s")
            i = j
        elif ch == "`":
            modes.append(["tpl", 0])
            paint(lab, out, i, i + 1, "t")
            i += 1
        elif ch == "{" and mode[0] == "interp":
            mode[1] += 1
            i += 1
        elif ch == "}" and mode[0] == "interp":
            if mode[1] == 0:
                modes.pop()
                paint(lab, out, i, i + 1, "t")
            else:
                mode[1] -= 1
            i += 1
        else:
            i += 1
    return lab, "".join(out)


def lex_rs(src):
    n = len(src)
    lab = ["c"] * n
    out = list(src)
    i = 0
    while i < n:
        ch = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i)
            j = n if j < 0 else j
            paint(lab, out, i, j, "k")
            i = j
        elif src.startswith("/*", i):
            depth, j = 0, i
            while j < n:
                if src.startswith("/*", j):
                    depth += 1
                    j += 2
                elif src.startswith("*/", j):
                    depth -= 1
                    j += 2
                    if depth == 0:
                        break
                else:
                    j += 1
            j = min(j, n)
            paint(lab, out, i, j, "k")
            i = j
        elif ch == "r" and (i == 0 or not (src[i - 1].isalnum() or src[i - 1] == "_")) and RAW_START.match(src, i):
            m = RAW_START.match(src, i)
            close = '"' + m.group(1)
            j = src.find(close, m.end())
            j = n if j < 0 else j + len(close)
            paint(lab, out, i, j, "s")
            i = j
        elif ch == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            j = min(j + 1, n)
            paint(lab, out, i, j, "s")
            i = j
        elif ch == "'":
            m = CHAR_LIT.match(src, i)
            if m:
                paint(lab, out, i, m.end(), "s")
                i = m.end()
            else:
                i += 1
        else:
            i += 1
    return lab, "".join(out)


_listings = {}


def _entries(d):
    if d not in _listings:
        try:
            _listings[d] = frozenset(os.listdir(d))
        except OSError:
            _listings[d] = frozenset()
    return _listings[d]


def exact_file(path):
    parts = os.path.normpath(path).split(os.sep)
    cur = os.sep
    for part in parts[1:-1]:
        if part not in _entries(cur):
            return False
        cur = os.path.join(cur, part)
    return parts[-1] in _entries(cur) and os.path.isfile(path)


def locate(candidates):
    for c in candidates:
        if exact_file(c):
            return c, "exact"
    for c in candidates:
        if os.path.isfile(c):
            return c, "loose"
    return None, None


def rel(p):
    return os.path.relpath(p, ROOT)


def fmt(ts):
    return datetime.datetime.fromtimestamp(ts).strftime("%Y-%m-%d %H:%M:%S")


def newest_in(target):
    d = os.path.dirname(target)
    probe = d
    while not os.path.isdir(probe) and probe != os.path.dirname(probe):
        probe = os.path.dirname(probe)
    note = "" if probe == d else "would-be directory missing, nearest existing ancestor shown"
    try:
        files = [e for e in os.scandir(probe) if e.is_file(follow_symlinks=False)]
    except OSError:
        files = []
    if files:
        newest = max(files, key=lambda e: e.stat(follow_symlinks=False).st_mtime)
        return fmt(newest.stat(follow_symlinks=False).st_mtime), rel(probe) + "/" + newest.name, note
    return fmt(os.stat(probe).st_mtime), rel(probe) + "/ (no files)", note


def examine(path, lexer, patterns, is_ts, broken, borderline):
    with open(path, "rb") as f:
        src = f.read().decode("utf-8", "replace")
    lab, masked = lexer(src)
    base = os.path.dirname(path)
    importer_ts = os.stat(path).st_mtime
    count = 0
    for rx in patterns:
        for m in rx.finditer(masked):
            count += 1
            spec = m.group(2)
            start_spec = m.start(2)
            line = masked.count("\n", 0, start_spec) + 1
            kind = re.sub(r"\s+", " ", masked[m.start():start_spec]).rstrip("'\"([{ ")
            context = {"c": "code", "t": "template literal (data)", "s": "string literal (data)"}[lab[m.start()]]
            target = os.path.normpath(os.path.join(base, spec))
            ext = os.path.splitext(spec)[1]
            if is_ts and ext not in EXPLICIT_EXTS:
                cands = [target] + [e.replace("{}", target) for e in EXTENSIONLESS]
            else:
                cands = [target]
            found, how = locate(cands)
            if found and how == "exact":
                continue
            record = {
                "importer": rel(path), "line": line, "kind": kind, "spec": spec,
                "importer_ts": importer_ts, "context": context,
            }
            if found:
                record["missing"] = rel(found)
                record["note"] = "resolves only case- or normalization-insensitively (macOS FS), breaks on Linux/CI"
                borderline.append(record)
                continue
            record["missing"] = rel(target)
            mapped = ""
            for sib in TS_SIBLINGS.get(ext, ()):
                cand = target[: -len(ext)] + sib
                if exact_file(cand):
                    mapped = rel(cand)
            record["note"] = ("TS .js->.ts mapping sibling exists: " + mapped) if mapped else ""
            record["newest"] = newest_in(target)
            (broken if context == "code" else borderline).append(record)
    return count


def report_ref(path, masked, lab, pos, kind, spec, target, is_dir, broken, borderline):
    line = masked.count("\n", 0, pos) + 1
    context = {"c": "code", "t": "template literal (data)", "s": "string literal (data)"}[lab[pos]]
    if is_dir:
        if os.path.isdir(target):
            return 0
        found, how = None, None
    else:
        found, how = locate([target])
        if how == "exact":
            return 0
    record = {"importer": rel(path), "line": line, "kind": kind, "spec": spec, "importer_ts": os.stat(path).st_mtime, "context": context}
    if found:
        record["missing"] = rel(found)
        record["note"] = "resolves only case- or normalization-insensitively (macOS FS), breaks on Linux/CI"
        borderline.append(record)
        return 1
    record["missing"] = rel(target)
    record["note"] = ""
    record["newest"] = newest_in(os.path.join(target, "_") if is_dir else target)
    (broken if context == "code" else borderline).append(record)
    return 1


def examine_rs(path, broken, borderline):
    with open(path, "rb") as f:
        src = f.read().decode("utf-8", "replace")
    lab, masked = lex_rs(src)
    base = os.path.dirname(path)
    count = 0
    mods = [m for m in MOD_DECL.finditer(masked) if lab[m.start()] == "c"]
    events = [(m.start(), "mod", m) for m in mods]
    events += [(m.start(), m.group(0), None) for m in re.finditer(r"[{}]", masked) if lab[m.start()] == "c"]
    events.sort(key=lambda e: e[0])
    depth, stack, pending = 0, [], {}

    def cur():
        return stack[-1][1] if stack else base

    for pos, kind, m in events:
        if kind == "mod":
            p, term = m.group(1), m.group(2)
            if term == "{":
                pending[m.end() - 1] = os.path.normpath(os.path.join(cur(), p)) if p else cur()
                if p:
                    count += report_ref(path, masked, lab, m.start(1), "#[path] mod {}", p, pending[m.end() - 1], True, broken, borderline)
            elif p:
                count += report_ref(path, masked, lab, m.start(1), "#[path] mod ;", p, os.path.normpath(os.path.join(cur(), p)), False, broken, borderline)
        elif kind == "{":
            depth += 1
            if pos in pending:
                stack.append((depth, pending.pop(pos)))
        else:
            if stack and stack[-1][0] == depth:
                stack.pop()
            depth -= 1
    covered = [(m.start(), m.end()) for m in mods]
    for m in PATH_ATTR.finditer(masked):
        if any(a <= m.start() < b for a, b in covered):
            continue
        count += report_ref(path, masked, lab, m.start(), "#[path]", m.group(1), os.path.normpath(os.path.join(base, m.group(1))), False, broken, borderline)
    for m in INCLUDE.finditer(masked):
        count += report_ref(path, masked, lab, m.start(), m.group(1) + "!", m.group(2), os.path.normpath(os.path.join(base, m.group(2))), False, broken, borderline)
    return count


def cell(v):
    return str(v).replace("|", "\\|").replace("\n", " ")


def render(broken, borderline, n_js, n_rs, n_refs, unreadable):
    broken.sort(key=lambda r: (-r["importer_ts"], r["importer"], r["line"]))
    borderline.sort(key=lambda r: (-r["importer_ts"], r["importer"], r["line"]))
    mapped = sum(1 for r in broken if r["note"].startswith("TS"))
    out = [
        "# Broken Relative Imports Scan (2026-12-08)",
        "",
        "Read-only audit of `" + ROOT + "`. Source: `broken-imports-scan.py` in this ticket folder.",
        "",
        "- Scanned: " + str(n_js) + " TypeScript/JavaScript files, " + str(n_rs) + " Rust files, " + str(n_refs) + " relative references.",
        "- Excluded directories: `.cache`, `node_modules`, `.🧬semio`, `target`, `.git`.",
        "- Unreadable files skipped: " + str(unreadable) + ".",
        "- Broken code references: " + str(len(broken)) + " (strict exact resolution; " + str(mapped) + " of them are `.js` specifiers whose `.ts` sibling exists, which TypeScript NodeNext maps but Node/bundlers without that mapping do not).",
        "- Borderline (data literals or case/normalization-only matches): " + str(len(borderline)) + ".",
        "",
        "Sorted by importing file mtime, newest first. `Newest in target dir` is the newest direct child file of the target's would-be directory.",
        "",
        "## Broken references",
        "",
        "| # | Importing file | Line | Kind | Specifier | Missing target | Importing mtime | Newest in target dir | Note |",
        "|---|---|---|---|---|---|---|---|---|",
    ]
    for idx, r in enumerate(broken, 1):
        nt, nname, nnote = r["newest"]
        newest_cell = nt + " " + nname + ((" (" + nnote + ")") if nnote else "")
        out.append("| " + " | ".join(cell(x) for x in [
            idx, "`" + r["importer"] + "`", r["line"], r["kind"], "`" + r["spec"] + "`", "`" + r["missing"] + "`",
            fmt(r["importer_ts"]), newest_cell, r["note"],
        ]) + " |")
    if not broken:
        out.append("| - | none | - | - | - | - | - | - | - |")
    out += [
        "",
        "## Borderline",
        "",
        "Matches inside string or template literals (test-fixture data, not executed as imports) and matches that resolve only on a case- or normalization-insensitive filesystem. Broken data literals are listed here too.",
        "",
        "| # | Importing file | Line | Context | Specifier | Target | Importing mtime | Note |",
        "|---|---|---|---|---|---|---|---|",
    ]
    for idx, r in enumerate(borderline, 1):
        out.append("| " + " | ".join(cell(x) for x in [
            idx, "`" + r["importer"] + "`", r["line"], r["context"], "`" + r["spec"] + "`", "`" + r["missing"] + "`",
            fmt(r["importer_ts"]), r.get("note", ""),
        ]) + " |")
    if not borderline:
        out.append("| - | none | - | - | - | - | - | - |")
    out += [
        "",
        "## Method and limits",
        "",
        "- JS/TS: comments blanked, string and template literals tracked (with `${}` nesting). Patterns: `import/export ... from`, bare `import`, `import()` with a `./` or `../` specifier.",
        "- Rust: comments (nested) and strings (raw strings included) blanked. Patterns: `#[path = ...]`, `include_str!`, `include_bytes!`, `include!`, resolved relative to the containing file.",
        "- Resolution: explicit code extensions must match exactly; extensionless specifiers try `.ts .mts .js .mjs .tsx .json /index.ts /🟦️.ts`.",
        "- Not covered: CommonJS `require()`, `import x = require()`, `import()` with template-literal specifiers, and regex literals containing quotes (may hide or mis-tokenise a single line).",
        "",
    ]
    with open(REPORT_PATH, "w", encoding="utf-8") as f:
        f.write("\n".join(out))


def main():
    broken, borderline = [], []
    n_js = n_rs = n_refs = unreadable = 0
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = sorted(d for d in dirnames if d not in EXCLUDED_DIRS)
        for name in sorted(filenames):
            path = os.path.join(dirpath, name)
            ext = os.path.splitext(name)[1]
            try:
                if ext in JS_EXTS:
                    n_js += 1
                    n_refs += examine(path, lex_js, JS_PATTERNS, True, broken, borderline)
                elif ext == ".rs":
                    n_rs += 1
                    n_refs += examine_rs(path, broken, borderline)
            except OSError as e:
                unreadable += 1
                sys.stderr.write("skip " + path + ": " + str(e) + "\n")
    render(broken, borderline, n_js, n_rs, n_refs, unreadable)
    print("broken=" + str(len(broken)) + " borderline=" + str(len(borderline)) + " js=" + str(n_js) + " rs=" + str(n_rs))
    print("report=" + REPORT_PATH)


if __name__ == "__main__":
    main()
