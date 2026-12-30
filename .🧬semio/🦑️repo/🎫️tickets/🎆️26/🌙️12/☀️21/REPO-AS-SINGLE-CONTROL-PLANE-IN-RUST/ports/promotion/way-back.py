import json, pathlib, shutil, sys

"""🔙️ Puts every entry of the implementation store back on the pointer saved before the promotion of 2026-12-23; writes nothing without --apply."""
root = pathlib.Path(__file__).resolve().parents[9]
store = root / ".🧬semio/🦑️repo/⚡️cache/implementation"
saved = pathlib.Path(__file__).resolve().parent / "before-20261223"
plan = []
for file in sorted(saved.glob("*.current.json")):
    entry = store / file.name.split(".")[0]
    pointer = json.loads(file.read_text())
    if not (entry / f"{pointer['digest']}.json").is_file():
        print(f"gone: {entry.name} {pointer['digest'][:12]}")
        continue
    plan.append((file, entry / "current.json"))
    print(f"{entry.name} -> {pointer['digest'][:12]}")
if "--apply" in sys.argv:
    for source, target in plan:
        staged = target.with_name("current.json.way-back")
        shutil.copyfile(source, staged)
        staged.replace(target)
    print(f"restored {len(plan)}")
