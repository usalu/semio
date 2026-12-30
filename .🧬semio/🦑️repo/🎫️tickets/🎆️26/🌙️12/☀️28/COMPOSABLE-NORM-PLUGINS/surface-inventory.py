"""Fills the surface inventory fixture with the bodies the six descriptors declare: surface-inventory.py <descriptor folder> <tree>…"""
import glob, json, os, re, sys
def panels(tabs, out):
    for tab in tabs:
        if tab.get("bodyKey"): out.append(tab["bodyKey"])
        panels(tab.get("children") or [], out)
apps = {app["id"]: app for f in glob.glob(f"{sys.argv[1]}/*/🔣️.json") for app in json.load(open(f, encoding="utf8"))["manifest"]["apps"]}
for tree in sys.argv[2:]:
    base = f"{tree}/🌎️hub/🧩️compositions/📕️norm/🖥️app-surface/🧪️tests"
    text = open(f"{base}/🧫️fixtures/🔣️.json", encoding="utf8").read(); fixture = json.loads(text)
    for row in fixture["rows"]:
        app = apps[row["appId"]]; keys = [w["bodyKey"] for w in app["windowKinds"]]; panels(app["panelTabs"], keys)
        row["bodyKeys"] = list(dict.fromkeys(keys))
    total = sum(len(row["bodyKeys"]) for row in fixture["rows"])
    open(f"{base}/🧫️fixtures/🔣️.json", "w", encoding="utf8").write(json.dumps(fixture, ensure_ascii=False, indent=2 if "\n  " in text else None) + "\n" * text.endswith("\n"))
    law = f"{base}/🧰️shared/🦀️.rs"; code = open(law, encoding="utf8").read()
    open(law, "w", encoding="utf8").write(re.sub(r"(row\.body_keys\.len\(\)\)\.sum::<usize>\(\), )\d+", rf"\g<1>{total}", code)); print(tree, total)
