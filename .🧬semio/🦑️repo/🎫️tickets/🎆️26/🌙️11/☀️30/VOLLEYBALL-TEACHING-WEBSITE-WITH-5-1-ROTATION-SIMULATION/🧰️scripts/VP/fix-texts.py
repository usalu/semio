"""✏️ Applies the measured-value corrections of text-fixes.json to the generator sources (and, given a path, to a saved asset or manifest) as exact string replacements.
python3 fix-texts.py [file ...]"""
import json, os, sys
here = os.path.dirname(os.path.abspath(__file__))
fixes = json.load(open(os.path.join(here, "text-fixes.json")))
for path in sys.argv[1:] or [os.path.join(here, n) for n in ("clips.ts", "volleyball-player.ts")]:
    s = open(path).read(); n = 0
    for a, b in fixes:
        for x, y in ((a, b), (json.dumps(a, ensure_ascii=False)[1:-1], json.dumps(b, ensure_ascii=False)[1:-1])):
            if x in s: n += s.count(x); s = s.replace(x, y)
    open(path, "w").write(s); print(os.path.basename(path), n)
