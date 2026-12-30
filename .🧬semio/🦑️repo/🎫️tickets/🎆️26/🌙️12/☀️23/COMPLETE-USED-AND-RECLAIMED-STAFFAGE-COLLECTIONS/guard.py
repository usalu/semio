"""🛡️ Detects catalogue files that went back to older content: `python3 guard.py record` notes the hash of every staffage document, `python3 guard.py check` lists documents whose bytes equal an earlier recorded version instead of the newest one, or that vanished, and staffage test files that were moved to `🧪️tests/🧰️support` but are back in their case folder ("resurrected files")."""
import hashlib, json, pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
CATALOG = HERE.parents[6] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
TESTS = CATALOG.parent / "🧪️tests"
MOVED = [f"🔭️multiview-coverage/{name}.ts" for name in ("⚓️landmarks", "📊️matrix", "🔎️scan", "🖨️proofs", "🗃️cells", "🪞️derived", "🧰️")] + ["🧊️three-views/🧰️.ts", "🧊️catalog-silhouette/🐍️.py", "🧊️catalog-silhouette/🔍️oracles", "🌊️flow-exports/🧱️expect.ts", "🌊️flow-obstacles/🧱️mesh.ts", "📏️print-size/🧰️d3-format.d.ts", "🧍️plan-projection/🐍️.py", "🖊️dwg-format/🦀️.rs", "🖊️dwg-reopen/🦀️.rs"]
LEDGER = HERE / "guard.json"
history = json.loads(LEDGER.read_text()) if LEDGER.exists() else {}
now = {str(p.relative_to(CATALOG)): hashlib.sha256(p.read_bytes()).hexdigest()[:16] for p in CATALOG.rglob("🔣️.json")}
if sys.argv[1] == "record":
    changed = 0
    for name, digest in now.items():
        versions = history.setdefault(name, [])
        if not versions or versions[-1] != digest:
            versions.append(digest)
            changed += 1
    LEDGER.write_text(json.dumps(history, ensure_ascii=False, indent=0, sort_keys=True))
    print(f"{len(now)} documents, {changed} new versions")
else:
    back = [n for n, v in history.items() if n in now and now[n] != v[-1] and now[n] in v[:-1]]
    gone = [n for n in history if n not in now]
    print(f"reverted {len(back)}, vanished {len(gone)}, changed {sum(n in now and now[n] not in v for n, v in history.items())}")
    print("\n".join(back + gone))
    resurrected = [name for name in MOVED if (TESTS / name).exists()]
    print(f"resurrected files {len(resurrected)}")
    print("\n".join(resurrected))
    sys.exit(bool(back or gone or resurrected))
