#!/usr/bin/env python3
"""H116 static census of Rust tests: zero-assertion #[test] fns and tests that grep source text.
Usage: rust-census.py <out.json> <root>..."""
import json, os, re, sys
out, *roots = sys.argv[1:]
SKIP = {"target", "node_modules", ".cache", "dist", "🗑️generated", "generated", ".nx"}
ASSERT = re.compile(r"\b(assert(_eq|_ne|_matches)?|debug_assert\w*|assert_\w+|expect_\w+|prop_assert\w*|proptest!|panic!|unreachable!)\b|\.unwrap_err\(|should_panic|matches!")
SRCREAD = re.compile(r'(include_str!|read_to_string|fs::read|read_source|std::fs::read)\s*\(?[^;]{0,200}?\.(rs|ts|tsx|toml|py|md)"')
SRCREAD2 = re.compile(r'(include_str!|read_to_string)\s*\(\s*[^)]*?(src/|\.rs)')
FN = re.compile(r"#\[(?:tokio::)?test(?:\([^\]]*\))?\]\s*(?:#\[[^\]]*\]\s*)*(?:async\s+)?fn\s+(\w+)\s*\([^)]*\)[^{]*\{")
def body(text, start):
    d = 1; i = start
    while i < len(text) and d:
        c = text[i]
        if c == '{': d += 1
        elif c == '}': d -= 1
        i += 1
    return text[start:i]
rows, files, tests = [], 0, 0
for root in roots:
    for dp, dn, fn in os.walk(root):
        dn[:] = [d for d in dn if d not in SKIP]
        for f in fn:
            if not f.endswith(".rs"): continue
            p = os.path.join(dp, f)
            try: text = open(p, encoding="utf8").read()
            except Exception: continue
            if "#[test]" not in text and "#[tokio::test" not in text: continue
            files += 1
            file_grep = 0
            for m in FN.finditer(text):
                tests += 1
                b = body(text, m.end())
                line = text.count("\n", 0, m.start()) + 1
                has_assert = bool(ASSERT.search(b))
                grep = bool(SRCREAD.search(b) or SRCREAD2.search(b)) and ".contains(" in b
                if not has_assert and "?" not in b and "unwrap" not in b and "expect(" not in b:
                    rows.append({"file": p, "name": m.group(1), "line": line, "kind": "zero-assertions"})
                elif not has_assert:
                    rows.append({"file": p, "name": m.group(1), "line": line, "kind": "result-only", "detail": "passes unless an unwrap/? fails; no assertion"})
                if grep:
                    file_grep += 1
                    rows.append({"file": p, "name": m.group(1), "line": line, "kind": "source-text", "detail": f"{len(b.splitlines())} lines"})
json.dump({"stat": {"files": files, "tests": tests}, "rows": rows}, open(out, "w"), ensure_ascii=False, indent=1)
by = {}
for r in rows: by[r["kind"]] = by.get(r["kind"], 0) + 1
print(json.dumps({"files": files, "tests": tests, "by": by}))
