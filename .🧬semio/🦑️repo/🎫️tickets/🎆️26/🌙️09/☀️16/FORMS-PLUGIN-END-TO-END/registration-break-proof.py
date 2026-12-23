#!/usr/bin/env python3
"""🧨️ Proves every Forms TypeScript test module executes: in a mirror of the repository outside the live tree (Forms copied, everything else linked) it inverts the expectations of one module at a time and reports whether the owning suite then fails more tests than before. Usage: python3 -I registration-break-proof.py <mirror-directory>"""
import os, re, shutil, subprocess, sys

root = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
mirror = os.path.abspath(sys.argv[1])
owned = ["✏️s", "🔌️plugins", "📋️forms"]
shutil.rmtree(mirror, ignore_errors=True)
source, target = root, mirror
for part in owned:
    os.makedirs(target, exist_ok=True)
    for name in os.listdir(source):
        if name != part:
            here = os.path.join(source, name)
            (os.symlink if os.path.isdir(here) else shutil.copy)(here, os.path.join(target, name))
    source, target = os.path.join(source, part), os.path.join(target, part)
shutil.copytree(source, target, symlinks=True)
artifact = os.path.join(target, "🗿️artifacts/📋️forms")

modules = []
for directory, names, files in os.walk(artifact):
    names[:] = [n for n in names if n not in ("node_modules", "🧫️fixtures")]
    if "🧪️tests" in os.path.relpath(directory, artifact).split(os.sep):
        modules += [os.path.join(directory, f) for f in files if f == "🟦️.ts"]
text = {m: open(m, encoding="utf-8").read() for m in modules}
suites = [m for m in modules if re.search(r'^\s*import\s*\{[^}\'"]*\b(?:test|it|describe)\b[^}\'"]*\}\s*from\s*["\']', text[m], re.M)]

INVERSIONS = [(r"\.not\.(toBe|toEqual|toStrictEqual)\(", r".__\1("), (r"\.(toBe|toEqual|toStrictEqual|toThrow|toMatchObject|toContain|toHaveLength)\(", r".not.\1("), (r"\.__(\w+)\(", r".\1("),
              (r"assert\.(deepEqual|deepStrictEqual)\(", "assert.notDeepStrictEqual("), (r"assert\.(equal|strictEqual)\(", "assert.notStrictEqual("), (r"\bassert\.ok\(", "assert.ok(!"), (r"\bassert\((?!\s*!)", "assert(!")]

def owners(module):
    if module in suites:
        return [module]
    exported = re.findall(r"^export\s+(?:async\s+)?function\s+(\w+)", text[module], re.M)
    functions = os.path.join(artifact, "🧪️tests/🧩️functions/🟦️.ts")
    if any(n.startswith("test") for n in exported):
        return [functions]
    return [s for s in suites if any(re.search(rf"\b{n}\b", text[s]) for n in exported)]

def run(suite):
    result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "test", "--timeout", "60000", "./" + os.path.relpath(suite, mirror)], cwd=mirror, capture_output=True, text=True, timeout=600)
    failed = set(re.findall(r"^\(fail\) (.*?)(?: \[[\d.]+ms\])?$", result.stdout + result.stderr, re.M))
    passed = re.search(r"^\s*(\d+) pass$", result.stdout + result.stderr, re.M)
    return failed, int(passed.group(1)) if passed else 0

baseline, unproven = {}, 0
for module in sorted(modules):
    label = os.path.relpath(module, artifact)
    if not owners(module):
        print(f"command-module {label}")
        continue
    broken = text[module]
    for pattern, replacement in INVERSIONS:
        broken = re.sub(pattern, replacement, broken)
    for suite in owners(module):
        baseline.setdefault(suite, run(suite))
        open(module, "w", encoding="utf-8").write(broken)
        failed, _ = run(suite)
        open(module, "w", encoding="utf-8").write(text[module])
        fresh = sorted(failed - baseline[suite][0])
        unproven += not fresh
        print(f"{'FAILS-WHEN-BROKEN' if fresh else 'NOT-PROVEN'} {label} via {os.path.relpath(suite, artifact)} baseline_pass={baseline[suite][1]} baseline_fail={len(baseline[suite][0])} newly_failed={len(fresh)} {fresh[:2]}", flush=True)
shutil.rmtree(mirror)
sys.exit(1 if unproven else 0)
