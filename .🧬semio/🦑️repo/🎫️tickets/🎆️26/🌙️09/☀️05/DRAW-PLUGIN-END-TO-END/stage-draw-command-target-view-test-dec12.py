from difflib import unified_diff
from hashlib import sha256
from pathlib import Path
import json

root = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar")
test = root / "🧪️tests/🟦️.ts"
before = test.read_bytes()
source = before.decode()
old = '''  expect(command.includes("injectActiveUtility(resolvedTargetViewState(session))")).toBe(true);
  expect(command.includes("injectActiveUtility(session.viewState)")).toBe(false);'''
new = '''  const target = command.match(/const (\\w+) = resolveSyncTargetSession\\(\\);/)?.[1];
  expect(target).toBeDefined();
  expect(command).toContain(`injectActiveUtility(resolvedTargetViewState(${target}))`);
  expect(command).not.toContain("injectActiveUtility(session.viewState)");
  expect(command).not.toContain(`injectActiveUtility(${target}.viewState)`);'''
assert source.count(old) == 1
updated = source.replace(old, new)
assert test.read_bytes() == before
stage = Path(".cache/dc1")
stage.mkdir()
out = stage / "tree" / test
assert len(str(out.resolve()).encode("utf-16-le")) // 2 <= 256
out.parent.mkdir(parents=True)
out.write_text(updated)
manifest = {"version":1,"id":"draw-command-target-view-test","lane":"agent","title":"Draw Command Target View Test","bases":{str(test):sha256(before).hexdigest()},"deletes":[]}
(stage / "stage.json").write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+"\n")
patch="".join(unified_diff(source.splitlines(True),updated.splitlines(True),f"a/{test}",f"b/{test}"))
with (Path(__file__).parent / "draw-command-target-view-test.DRAFT.patch").open("x") as f: f.write(patch)
print(json.dumps(manifest,ensure_ascii=False))
