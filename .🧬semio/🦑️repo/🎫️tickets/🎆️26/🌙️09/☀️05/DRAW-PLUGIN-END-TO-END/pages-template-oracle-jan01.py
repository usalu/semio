import json
from pathlib import Path
import runpy
import subprocess

here = Path(__file__).resolve().parent
cases = json.loads((here / "pages-template-oracle-jan01.json").read_text())
parser = runpy.run_path(str(here / "verify-pages-inventory-dec28.py"))["LaunchPage"]
js = r"""
import { parse } from "parse5";
const cases = await Bun.file(process.argv[1]).json();
const entries = node => [
  ...(node.tagName === "script" && node.attrs?.some(a => a.name === "type" && a.value === "module")
    ? [node.attrs.find(a => a.name === "src")?.value ?? null] : []),
  ...(node.childNodes ?? []).flatMap(entries),
];
console.log("ORACLE=" + JSON.stringify(cases.map(item => entries(parse(item.html)))));
"""
result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "-e", js, str(here / "pages-template-oracle-jan01.json")], text=True, capture_output=True, check=True)
actual = json.loads(next(line.removeprefix("ORACLE=") for line in result.stdout.splitlines() if line.startswith("ORACLE=")))
assert actual == [case["active"] for case in cases], actual
observed = []
for case in cases:
    page = parser()
    page.feed(case["html"])
    observed.append(page.entries)
assert observed == actual, (observed, actual)

import hashlib
import tempfile
verify = runpy.run_path(str(here / "verify-pages-inventory-dec28.py"))["verify_launch_pages"]
digest = hashlib.sha256(b"boot").hexdigest()
name = "semio-boot-" + digest[:16] + ".js"
paths = {name: {"start": True, "sha256": digest}}
with tempfile.TemporaryDirectory(dir=here / "🗑️generated") as directory:
    root = Path(directory)
    recovery = f'<base href="/"><meta name="robots" content="noindex"><script type="module" src="/{name}"></script>'
    (root / "404.html").write_text(recovery)
    (root / "index.html").write_text(f'<template><script type="module" src="/{name}"></script></template>')
    try:
        verify(root, paths)
    except ValueError:
        pass
    else:
        raise AssertionError("inert bootstrap was accepted")
    (root / "index.html").write_text(f'<script type="module" src="/{name}"></script><template><template><script type="module" src="/wrong.js"></script></template></template>')
    assert verify(root, paths) == name
print("parse5 and Pages verification agree on active and inert bootstrap entries")
