#!/usr/bin/env python3
"""Writes the stage's texts below <out> with every relative import made absolute: the stage copy when the target is in the stage, else live. Usage: python3 -I compose.py <out>"""
import os, posixpath, re, sys
LIVE = "/Users/ueli/Documents/semio"
STAGE = os.path.expanduser("~/.local/share/semio/clean-up-only-from-a-real-checkout-stage/tree")
OUT = os.path.abspath(sys.argv[1])
staged = {os.path.relpath(os.path.join(d, f), STAGE) for d, _, fs in os.walk(STAGE) for f in fs}
pattern = re.compile(r'((?:from\s*|import\s*\(\s*|import\s*|require\s*\(\s*|createRequire\(import\.meta\.url\)\(\s*)")(\.\.?/[^"]+)(")')
for path in staged:
    text = open(os.path.join(STAGE, path), encoding="utf-8").read()
    if path.endswith((".ts", ".mjs")):
        def rewrite(match):
            target = posixpath.normpath(posixpath.join(posixpath.dirname(path), match.group(2)))
            return match.group(1) + os.path.join(OUT if target in staged else LIVE, target) + match.group(3)
        text = pattern.sub(rewrite, text)
        text = text.replace('from "ajv";', 'from "' + os.path.join(LIVE, "node_modules/ajv/dist/ajv.js") + '";')
    out = os.path.join(OUT, path)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    open(out, "w", encoding="utf-8").write(text)
