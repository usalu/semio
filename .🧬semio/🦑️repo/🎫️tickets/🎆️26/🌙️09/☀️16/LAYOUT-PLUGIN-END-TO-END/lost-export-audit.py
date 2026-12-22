#!/usr/bin/env python3
"""🔎 Read-only audit: top-level exports dropped from the working tree versus HEAD that are still referenced elsewhere.

Links:
- https://git-scm.com/docs/git-diff
- https://git-scm.com/docs/git-grep
"""

import os
import re
import subprocess
from collections import Counter, defaultdict
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
OUTPUT_NAME = "LOST-EXPORT-AUDIT-20261221.md"
SOURCE_SUFFIXES = (".ts", ".mjs", ".rs")
GREP_GLOBS = ("*.ts", "*.mjs", "*.rs", "*.tsx")
EXCLUDED_DIRS = {".cache", "node_modules", ".git", "target", ".🧬semio"}
EXCLUDED_GLOBS = (
    ":(exclude,glob)**/node_modules/**",
    ":(exclude,glob)**/target/**",
    ":(exclude,glob)**/.cache/**",
    ":(exclude,glob).🧬semio/**",
)
GREP_CHUNK = 80
MAX_ROWS = 60
REFS_PER_NAME = 3

TS_EXPORT = re.compile(
    r"^export\s+(?:default\s+)?(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?"
    r"(?:const\s+enum|function\s*\*?|const|let|var|class|type|interface|enum|namespace)"
    r"\s*\*?\s*([A-Za-z_$][\w$]*)",
    re.M,
)
TS_BRACES = re.compile(r"^export\s+(?:type\s+)?\{([^}]*)\}", re.M)
RS_EXPORT = re.compile(
    r"^pub(?:\([^)]*\))?\s+(?:(?:async|unsafe)\s+|const\s+(?=fn\b))*"
    r"(?:fn|struct|enum|trait|type|const|static|mod)\s+([A-Za-z_]\w*)",
    re.M,
)
RS_USE_ALIAS = re.compile(r"^pub(?:\([^)]*\))?\s+use\s+[^;]*?\bas\s+([A-Za-z_]\w*)\s*;", re.M)
RS_USE_LAST = re.compile(r"^pub(?:\([^)]*\))?\s+use\s+(?:[\w:]+::)?([A-Za-z_]\w*)\s*;", re.M)
IDENT = re.compile(r"[A-Za-z_$][\w$]*")


def git(repo, *args, check=True):
    return subprocess.run(
        ["git", "-c", "core.quotepath=false", "-C", str(repo), *args],
        capture_output=True,
        check=check,
    ).stdout


def exports_of(text, suffix):
    if suffix == ".rs":
        found = {m.group(1) for m in RS_EXPORT.finditer(text)}
        found.update(m.group(1) for m in RS_USE_ALIAS.finditer(text))
        found.update(m.group(1) for m in RS_USE_LAST.finditer(text))
        return found
    names = {m.group(1) for m in TS_EXPORT.finditer(text)}
    for m in TS_BRACES.finditer(text):
        for item in m.group(1).split(","):
            item = re.sub(r"^\s*type\s+", "", item).strip()
            if not item:
                continue
            exported = re.split(r"\s+as\s+", item)[-1].strip()
            if exported != "default":
                names.add(exported)
    return names


def read_text(path):
    return path.read_text(encoding="utf-8", errors="replace") if path.is_file() else ""


def head_text(repo, rel):
    return git(repo, "show", f"HEAD:{rel}", check=False).decode("utf-8", errors="replace")


def working_sources(repo):
    for root, dirs, files in os.walk(repo):
        dirs[:] = [d for d in dirs if d not in EXCLUDED_DIRS]
        for name in files:
            if name.endswith(SOURCE_SUFFIXES):
                yield Path(root) / name


def chunks(items, size):
    for start in range(0, len(items), size):
        yield items[start:start + size]


def main():
    repo = Path(git(SCRIPT_DIR, "rev-parse", "--show-toplevel").decode("utf-8").strip())

    raw = git(repo, "diff", "--no-renames", "--name-only", "-z", "HEAD").decode("utf-8")
    changed = sorted(p for p in raw.split("\0") if p.endswith(SOURCE_SUFFIXES))

    dropped_by_name = defaultdict(set)
    for rel in changed:
        suffix = Path(rel).suffix
        head_names = exports_of(head_text(repo, rel), suffix)
        work_names = exports_of(read_text(repo / rel), suffix)
        for name in head_names - work_names:
            dropped_by_name[name].add(rel)

    export_index = defaultdict(set)
    for path in working_sources(repo):
        rel = path.relative_to(repo).as_posix()
        for name in exports_of(read_text(path), path.suffix):
            export_index[name].add(rel)

    moved_rows = []
    pending = defaultdict(set)
    for name, rels in sorted(dropped_by_name.items()):
        for rel in sorted(rels):
            others = sorted(export_index.get(name, set()) - {rel})
            if others:
                moved_rows.append((rel, name, others[0]))
            else:
                pending[name].add(rel)

    refs_count = Counter()
    refs_examples = defaultdict(list)
    names = sorted(pending)
    for chunk in chunks(names, GREP_CHUNK):
        chunk_set = set(chunk)
        args = ["grep", "-n", "-I", "-w", "-F", "--null"]
        for name in chunk:
            args += ["-e", name]
        args += ["--", *GREP_GLOBS, *EXCLUDED_GLOBS]
        out = git(repo, *args, check=False).decode("utf-8", errors="replace")
        for line in out.split("\n"):
            if "\0" not in line:
                continue
            path, _, rest = line.partition("\0")
            lineno, _, content = rest.partition(":")
            for ident in set(IDENT.findall(content)) & chunk_set:
                if path in pending[ident]:
                    continue
                refs_count[ident] += 1
                if len(refs_examples[ident]) < REFS_PER_NAME:
                    refs_examples[ident].append(f"{path}:{lineno}")

    rows = []
    unreferenced = 0
    for name in names:
        if not refs_count[name]:
            unreferenced += len(pending[name])
            continue
        for rel in sorted(pending[name]):
            rows.append((refs_count[name], rel, name))
    rows.sort(key=lambda r: (-r[0], r[1], r[2]))

    dropped_total = len(moved_rows) + sum(len(v) for v in pending.values())
    per_dir = Counter(rel.split("/")[0] for _, rel, _ in rows)

    lines = [
        "# Lost-export audit 2026-12-21",
        "",
        "Read-only audit by `lost-export-audit.py`. It compares top-level exports of changed `.ts`, `.mjs` and `.rs` files between `HEAD` and the working tree. "
        "A name exported in `HEAD` but absent from the working copy is either **moved** (still exported from another working file, listed separately) "
        "or **dropped**. Dropped names are searched with `git grep -w` over tracked working-tree files, excluding the defining file. "
        "Untracked files are not searched. Rust covers column-0 `pub` items only; `fn` inside trait and impl bodies is skipped.",
        "",
        f"- Changed source files: {len(changed)}",
        f"- Dropped export declarations: {dropped_total}",
        f"- Moved (excluded from table): {len(moved_rows)}",
        f"- Dropped and referenced elsewhere (table): {len(rows)}",
        f"- Dropped without references: {unreferenced}",
        "",
        "## Dropped and still referenced",
        "",
        "| File | Name | Refs | Referencing locations (up to 3) |",
        "| --- | --- | ---: | --- |",
    ]
    for count, rel, name in rows:
        locs = "; ".join(f"`{loc}`" for loc in refs_examples[name])
        lines.append(f"| `{rel}` | `{name}` | {count} | {locs} |")
    if not rows:
        lines.append("| - | - | - | none |")

    lines += [
        "",
        "## Row counts per top-level directory",
        "",
        "| Top-level directory | Rows |",
        "| --- | ---: |",
    ]
    for directory, count in sorted(per_dir.items()):
        lines.append(f"| `{directory}` | {count} |")

    lines += [
        "",
        "## Moved (renamed or relocated)",
        "",
        "| File | Name | Still exported from |",
        "| --- | --- | --- |",
    ]
    for rel, name, other in sorted(moved_rows):
        lines.append(f"| `{rel}` | `{name}` | `{other}` |")
    if not moved_rows:
        lines.append("| - | - | none |")
    lines.append("")

    markdown = "\n".join(lines)
    (SCRIPT_DIR / OUTPUT_NAME).write_text(markdown, encoding="utf-8")

    print(markdown)
    print(f"\nWritten: {SCRIPT_DIR / OUTPUT_NAME}")


if __name__ == "__main__":
    main()
