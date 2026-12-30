"""🪞️ Lays the files of one stage and the try driver into a mirror folder. An import of a staged file stays relative; every other relative import becomes the absolute path of the live file, so no test harness, stage overlay or sweep is needed.

usage: python3 -I mirror.py <checkout> <stage> <driver> <path of the driver in the tree> <mirror>"""
import json, os, re, sys

live, stage, driver, place, mirror = sys.argv[1:]
staged = {path: os.path.join(stage, "tree", path) for path in json.load(open(os.path.join(stage, "stage.json")))["bases"]}
staged[place] = driver
for path, source in staged.items():
    if not os.path.exists(source):
        continue
    text = open(source).read()
    if path.endswith(".ts"):
        def point(match):
            target = os.path.normpath(os.path.join(os.path.dirname(path), match.group(2)))
            return match.group(0) if target in staged else match.group(1) + os.path.join(live, target) + match.group(1)
        text = re.sub(r"""(["'])(\.\.?/[^"'\n]*\.(?:ts|mts|mjs|json))\1""", point, text)
    os.makedirs(os.path.dirname(os.path.join(mirror, path)), exist_ok=True)
    open(os.path.join(mirror, path), "w").write(text)
