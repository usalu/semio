#!/usr/bin/env python3
"""🔁 Converts every store `preflight` implementor and declaration from `Result<ArtifactStoreOneItemFootprint, String | &'static str>` to `Result<..., ArtifactStorePreflightError>` (a `ValueError`). Every file is re-read immediately before its own rewrite and written back atomically. Usage: convert-preflight-to-value-error.py [--apply]; the default is a dry run that lists the files and the number of rewritten signatures."""
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
APPLY = "--apply" in sys.argv
ROOTS = [ROOT / "🧰️framework", ROOT / "✏️s"]
SIG = re.compile(r"fn preflight\b")
ERR = re.compile(r"(ArtifactStoreOneItemFootprint)\s*,\s*(String|&'static str)\s*>")


def scan_end(text, start):
    """Index just past the brace block opening at `start` (a `{`), skipping strings, chars and comments."""
    depth, i, n = 0, start, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            i = text.find("\n", i)
            if i < 0:
                return n
        elif text.startswith("/*", i):
            i = text.find("*/", i) + 2
            continue
        elif c == '"':
            i += 1
            while text[i] != '"':
                i += 2 if text[i] == "\\" else 1
        elif text.startswith("r#", i) or text.startswith('r"', i):
            m = re.match(r'r(#*)"', text[i:])
            if m:
                i = text.find('"' + m.group(1), i + len(m.group(0))) + len(m.group(0)) - 1
        elif c == "'":
            m = re.match(r"'(\\.[^']*|[^'\\])'", text[i:])
            if m:
                i += len(m.group(0)) - 1
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise ValueError("unbalanced block")


def rewrite(text):
    out, pos, count, bare = [], 0, 0, False
    for m in SIG.finditer(text):
        if m.start() < pos:
            continue
        arrow = text.find("->", m.end())
        header_end = min(x for x in (text.find("{", arrow), text.find(";", arrow)) if x >= 0)
        header = text[m.start():header_end]
        e = ERR.search(header)
        if not e or "HistoryLane" not in header:
            continue
        prefix = re.search(r"((?:[A-Za-z_][A-Za-z0-9_]*::)*)ArtifactStoreOneItemFootprint\s*,", header).group(1)
        new_header = header[:e.start()] + f"{prefix}ArtifactStoreOneItemFootprint, {prefix}ArtifactStorePreflightError>" + header[e.end():]
        bare = bare or prefix == ""
        foot = f"{prefix}ArtifactStoreOneItemFootprint"
        if text[header_end] == ";":
            out.append(text[pos:m.start()] + new_header)
            pos = header_end
        else:
            end = scan_end(text, header_end)
            body = text[header_end + 1:end - 1]
            old_err = e.group(2)
            out.append(text[pos:m.start()] + new_header + "{ (|| -> Result<" + foot + ", " + old_err + "> {" + body + "})().map_err(" + prefix + "artifact_store_preflight_refusal) }")
            pos = end
        count += 1
    out.append(text[pos:])
    result = "".join(out)
    if count and bare:
        result = import_bare(result)
    return result, count


USE = re.compile(r"(?m)^(?P<indent>[ \t]*)use\s+(?P<body>[^;]*?\bArtifactStoreOneItemFootprint\b[^;]*);")


def import_bare(text):
    """Adds the error alias and refusal helper beside every private `use` that imports the footprint, so bare uses resolve."""
    def patch(m):
        body = m.group("body")
        if "ArtifactStorePreflightError" in body:
            return m.group(0)
        names = "ArtifactStoreOneItemFootprint, ArtifactStorePreflightError, artifact_store_preflight_refusal"
        if "{" in body:
            body = re.sub(r"\bArtifactStoreOneItemFootprint\b", names, body, count=1)
        else:
            body = re.sub(r"^(.*)::ArtifactStoreOneItemFootprint$", lambda x: x.group(1) + "::{" + names + "}", body.strip(), flags=re.S)
        return f"{m.group('indent')}use {body};"
    return USE.sub(patch, text)


def main():
    total = files = 0
    for base in ROOTS:
        for dirpath, dirs, names in os.walk(base):
            dirs[:] = [d for d in dirs if d not in ("node_modules", "target", ".git")]
            for name in names:
                if not name.endswith(".rs"):
                    continue
                path = Path(dirpath, name)
                try:
                    text = path.read_text(encoding="utf-8")
                except (OSError, UnicodeError):
                    continue
                if "fn preflight" not in text or "HistoryLane" not in text:
                    continue
                text = path.read_text(encoding="utf-8")
                new, count = rewrite(text)
                if not count:
                    continue
                files += 1
                total += count
                print(f"{count:3d} {path.relative_to(ROOT)}")
                if APPLY:
                    temporary = path.with_name(path.name + ".preflight.tmp")
                    temporary.write_text(new, encoding="utf-8")
                    temporary.replace(path)
    print(f"{total} signatures in {files} files" + ("" if APPLY else " (dry run)"))


main()
