"""🧹️ Bounds `.cache/f/closure-content` by a ledger area of 1 GiB and seven days; the run records give up that GiB, so the native root maximum stays. `--check` (default) verifies every anchor and writes nothing; `--write` applies; `--report` lists, read-only, what the first run of the collector would remove. Run from the repository root or pass it as last argument."""
import pathlib
import sys
import time

arguments = [value for value in sys.argv[1:] if not value.startswith("--")]
root = pathlib.Path(arguments[0] if arguments else ".").resolve()
files = pathlib.Path(__file__).resolve().parent / "files"
library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
policy = f"{library}/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json"
inputs = f"{library}/🏗️build/🕸️graph/📥️inference/🧭️script-inputs"
script = f"{inputs}/🟨️.mjs"
area = """    {
      "id": "closure-content",
      "root": "native",
      "kind": "tree",
      "restorableOffline": true,
      "directory": "f/closure-content",
      "within": "fleet-state",
      "budget": {
        "bytes": 1073741824
      },
      "collect": {
        "unusedAgeMs": 604800000,
        "quietMs": 3600000,
        "custody": "quiet"
      },
      "writers": [
        "%s"
      ],
      "purpose": {
        "en": "Content records of closures: the files each closure reached with their digests. A removed record only makes its row stale.",
        "de": "Inhaltsnachweise der Abschlüsse: die je Abschluss erreichten Dateien mit ihren Prüfsummen. Ein entfernter Nachweis macht nur seine Zeile ungültig."
      }
    },
""" % script
edits = [
    (policy, '"directory": "f/runs",\n      "within": "fleet-state",\n      "budget": {\n        "bytes": 8589934592', '"directory": "f/runs",\n      "within": "fleet-state",\n      "budget": {\n        "bytes": 7516192768'),
    (policy, '    {\n      "id": "run-records",\n', area + '    {\n      "id": "run-records",\n'),
    (script, 'rmSync as vRmV1 } from "node:fs";', 'rmSync as vRmV1, utimesSync as vUtimesV1 } from "node:fs";'),
    (script, "/** 🔎️ The names beside each file of a content record", "/** 🕰️ Renews a content record that a reader or writer meets, at most once per `CLOSURE_CONTENT_RENEW_MS`, so the collector sees its last use where access times do not advance. */\nconst CLOSURE_CONTENT_RENEW_MS = 600000;\nfunction renewClosureContentV1(path) {\n  try { const now = new Date(); if (now.getTime() - vLstatV1(path).mtimeMs > CLOSURE_CONTENT_RENEW_MS) vUtimesV1(path, now, now); } catch {}\n}\n/** 🔎️ The names beside each file of a content record"),
    (script, "    if (existsSync(target)) return;\n    vMkdirV1(directory", "    if (existsSync(target)) { renewClosureContentV1(target); return; }\n    vMkdirV1(directory"),
    (script, "  let record; try { record = JSON.parse(vReadV1(join(closureContentDirectoryV1(workspaceRoot), closureContentNameV1(segments, fact)), \"utf8\")); } catch { return false; }\n", "  const path = join(closureContentDirectoryV1(workspaceRoot), closureContentNameV1(segments, fact));\n  let record; try { record = JSON.parse(vReadV1(path, \"utf8\")); } catch { return false; }\n"),
    (script, "  }\n  return true;\n}\n/** 🪪️ Whether the `closure-graph` row", "  }\n  renewClosureContentV1(path);\n  return true;\n}\n/** 🪪️ Whether the `closure-graph` row"),
]
tests = f"{inputs}/🌳️closure-graph/🧪️tests/🧹️pruning"
created = {f"{tests}/🟦️.ts": "test.ts", f"{tests}/🐍️.py": "oracle.py", f"{tests}/🔣️.json": "cases.json"}

if "--report" in sys.argv:
    now = time.time()
    rows = sorted((now - entry.stat().st_mtime, entry.name, entry.stat().st_size) for entry in (root / ".cache/f/closure-content").iterdir() if entry.is_file())
    remaining, removed = sum(row[2] for row in rows), [row for row in rows if row[0] >= 604800]
    remaining -= sum(row[2] for row in removed)
    for row in reversed([row for row in rows if 3600 <= row[0] < 604800]):
        if remaining <= 1073741824:
            break
        removed.append(row)
        remaining -= row[2]
    print(f"{len(rows)} records, {sum(row[2] for row in rows)} bytes; the first run would remove {len(removed)} records, {sum(row[2] for row in removed)} bytes, and keep {remaining} bytes")
    sys.exit()
texts, failures = {}, []
for name, old, new in edits:
    text = texts.get(name) or (root / name).read_text(encoding="utf-8")
    if new in text:
        texts[name] = text
    elif text.count(old) != 1:
        failures.append(f"{name}: {text.count(old)} matches for {old[:60]!r}")
        texts[name] = text
    else:
        texts[name] = text.replace(old, new)
for name, source in created.items():
    target, text = root / name, (files / source).read_text(encoding="utf-8")
    if target.exists() and target.read_text(encoding="utf-8") != text:
        failures.append(f"{name}: exists with other content")
    texts[name] = text
if failures:
    sys.exit("\n".join(failures))
for name, text in texts.items():
    target = root / name
    changed = not target.exists() or target.read_text(encoding="utf-8") != text
    if "--write" in sys.argv and changed:
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(text.encode("utf-8"))
    print(("written " if "--write" in sys.argv else "would write ") + name if changed else "already " + name)
