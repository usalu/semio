#!/usr/bin/env python3
"""🧮️ Second implementation of the crate Source count of `readRustSourceClosureV1`: raw bytes of every
authored `.rs` file reached from the library entry through cfg-selected `mod` and `include!` mounts;
`include_str!`/`include_bytes!` data is not counted. Figures: present, chart removed, readout mounted,
chart and readout as their own crate."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
KIT = ROOT / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits"
CHART = KIT / "📈️chart/🦀️.rs"
READOUT = KIT / "📈️chart/🎯️readout/🦀️.rs"
LIMIT = 262144
TOKEN = re.compile(
    r'//[^\n]*|/\*.*?\*/|(?P<s>b?r(?P<h>#*)".*?"(?P=h)|b?"(?:\\.|[^"\\])*")'
    r"|b?'(?:\\[^']+|[^'\\])'|(?P<w>[A-Za-z_]\w*)|(?P<p>\S)",
    re.S,
)


def tokens(path):
    found = TOKEN.finditer(path.read_text(encoding="utf-8"))
    return [m.group("s") or m.group("w") or m.group("p") for m in found if m.lastgroup in ("s", "w", "p", "h")]


def closing(toks, at):
    depth = 0
    for index in range(at, len(toks)):
        depth += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(toks[index], 0)
        if depth == 0:
            return index
    raise ValueError("unbalanced")


def literal(token):
    return token[token.index('"') + 1 : token.rindex('"')]


def predicate(toks, cfg):
    if toks[0] in ("all", "any", "not"):
        parts, start, depth = [], 2, 0
        for index in range(2, len(toks)):
            depth += {"(": 1, ")": -1}.get(toks[index], 0)
            if depth < 0 or (depth == 0 and toks[index] == ","):
                if index > start:
                    parts.append(predicate(toks[start:index], cfg))
                start = index + 1
        return all(parts) if toks[0] == "all" else any(parts) if toks[0] == "any" else not parts[0]
    return (toks[0] if len(toks) == 1 else f"{toks[0]}={literal(toks[2])}") in cfg


def closure(entry, cfg, seen):
    def visit(path, base):
        path = path.resolve()
        if path in seen:
            return
        seen[path] = path.stat().st_size
        toks = tokens(path)

        def scope(start, end, module_base, file_scope):
            index, mount, live = start, None, True
            while index < end:
                word = toks[index]
                if word == "#":
                    opened = index + (2 if toks[index + 1] == "!" else 1)
                    close = closing(toks, opened)
                    body = toks[opened + 1 : close]
                    if body[0] == "cfg":
                        live = live and predicate(body[2:-1], cfg)
                    if body[0] == "path":
                        mount = literal(body[2])
                    index = close + 1
                    continue
                if word == "mod" and re.match(r"[A-Za-z_]", toks[index + 1]):
                    name, boundary = toks[index + 1], index + 2
                    if toks[boundary] == "{":
                        close = closing(toks, boundary)
                        if live:
                            scope(boundary + 1, close, module_base / (mount or name), False)
                        index = close
                    elif live:
                        if mount:
                            child = (path.parent if file_scope else module_base) / mount
                        else:
                            child = module_base / f"{name}.rs"
                            child = child if child.exists() else module_base / name / "mod.rs"
                        flat = mount is None and child.name == f"{name}.rs"
                        visit(child, child.parent / name if flat else child.parent)
                    index, mount, live = index + 1, None, True
                    continue
                if word == "include" and toks[index + 1] == "!" and live:
                    target = path.parent / literal(toks[index + 3])
                    visit(target, target.parent)
                if word in ("(", "[", "{"):
                    close = closing(toks, index)
                    if live:
                        scope(index + 1, close, module_base, file_scope)
                    index = close
                if toks[index] in (";", "}", ","):
                    mount, live = None, True
                index += 1

        scope(0, len(toks), base, True)

    visit(entry, entry.parent)
    return seen


def measure(cfg, entries, without=()):
    seen = {path.resolve(): 0 for path in without}
    for entry in entries:
        closure(entry, cfg, seen)
    sizes = [size for size in seen.values() if size]
    return len(sizes), sum(sizes)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    library = KIT / "🦀️.rs"
    for name, cfg in (("lib", set()), ("lib-test", {"test"})):
        rows = {
            "present": measure(cfg, [library]),
            "chart removed": measure(cfg, [library], [CHART]),
            "readout mounted here": measure(cfg, [library, READOUT]),
            "chart+readout crate": measure(cfg, [CHART, READOUT]),
            "rich crate": measure(cfg, [KIT / "🧱️rich/🦀️.rs"]),
        }
        for row, (files, size) in rows.items():
            print(f"{name:8} {row:22} files={files:3} bytes={size:7} of {LIMIT} ({size * 100 / LIMIT:.0f}%)")


if __name__ == "__main__":
    main()
