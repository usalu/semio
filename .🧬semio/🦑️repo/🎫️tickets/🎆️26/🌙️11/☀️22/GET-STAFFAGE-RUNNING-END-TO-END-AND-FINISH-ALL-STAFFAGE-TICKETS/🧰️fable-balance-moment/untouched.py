"""🧾️ What changed in catalog files against the last commit, member by member: untouched.py <asset id>… prints per asset the changed top-level members, the changed clips and their members, the changed poses and their members, and the new anchors; `shape untouched` when rig, volumes, representations, symbols and the bones and root of every pose are identical, so the silhouette of every pose is the one of the commit."""
import glob, json, subprocess, sys

ROOT = "/Users/ueli/Documents/semio"
CATALOG = "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
same = lambda a, b: json.dumps(a, sort_keys=True) == json.dumps(b, sort_keys=True)
for asset in sys.argv[1:]:
    path = glob.glob(f"{ROOT}/{CATALOG}/*/{asset}/🔣️.json")[0]
    now = json.load(open(path, encoding="utf-8"))["asset"]
    was = json.loads(subprocess.run(["git", "-C", ROOT, "show", f"HEAD:{path[len(ROOT) + 1:]}"], capture_output=True, check=True).stdout)["asset"]
    members = [key for key in dict.fromkeys([*was, *now]) if not same(was.get(key), now.get(key))]
    by = lambda items: {item["id"]: item for item in items}
    notes = []
    for group in ("clips", "poses", "anchors"):
        before, after = by(was[group]), by(now[group])
        for key in after:
            if key not in before:
                notes.append(f"{group[:-1]} {key} new")
            elif not same(before[key], after[key]):
                notes.append(f"{group[:-1]} {key}: " + ", ".join(m for m in dict.fromkeys([*before[key], *after[key]]) if not same(before[key].get(m), after[key].get(m))))
        notes += [f"{group[:-1]} {key} removed" for key in before if key not in after]
    shape = all(same(was.get(m), now.get(m)) for m in ("rig", "volumes", "representations", "symbols", "dimensions")) and all(same(by(was["poses"]).get(p["id"], {}).get(m), p.get(m)) for p in now["poses"] for m in ("bones", "root", "ground"))
    print(f"{asset}: members {', '.join(members) or 'none'}; {'shape untouched' if shape else 'SHAPE CHANGED'}")
    for note in notes:
        print(f"  {note}")
