"""🐍️ Independent oracle of the module closure the seal captures: static imports and quoted relative file literals of every code file, transitively, printed as the count and the sorted paths. @see ./🟦️.ts"""
import os
import re
import sys

STATIC = re.compile(r"""(?:^|[;{}\n])[ \t]*(?:import(?![ \t]+type[ \t{*])(?:[^"';]*?[ \t}*]from)?|export(?![ \t]+type[ \t{*])[ \t]*(?:\*(?:[ \t]+as[ \t]+[\w$]+)?|\{[^}"';]*\})[ \t]*from)[ \t]*(["'])(\.{1,2}/[^"'\n]+)\1""")
LITERAL = re.compile(r"""(["'])(\.{1,2}/[^"'\\\r\n]+\.(?:[cm]?[jt]sx?|json))\1""")
CODE = (".ts", ".mts", ".cts", ".tsx", ".js", ".mjs", ".cjs", ".jsx")
DECLARATION = re.compile(r"\.d\.[cm]?ts$")


def closure(entries):
    seen, pending = set(), [os.path.abspath(entry) for entry in entries]
    while pending:
        path = pending.pop()
        if path in seen:
            continue
        seen.add(path)
        if not path.endswith(CODE):
            continue
        with open(path, encoding="utf8") as handle:
            text = handle.read()
        base = os.path.dirname(path)
        for match in STATIC.finditer(text):
            pending.append(os.path.normpath(os.path.join(base, match.group(2))))
        for match in LITERAL.finditer(text):
            target = os.path.normpath(os.path.join(base, match.group(2)))
            if not DECLARATION.search(target) and os.path.exists(target):
                pending.append(target)
    return sorted(seen)


paths = closure(sys.argv[1:])
print(len(paths))
print("\n".join(paths))
