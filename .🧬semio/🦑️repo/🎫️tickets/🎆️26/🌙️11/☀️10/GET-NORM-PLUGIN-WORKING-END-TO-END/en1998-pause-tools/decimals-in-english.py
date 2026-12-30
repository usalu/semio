"""🇬🇧️ Lists every German number conversion that is not provably on the German side: second argument of a two-language call, a `*_de` binding, a `de`/`german` branch or `.german(…)`. usage: python3 -I decimals-in-english.py <✳️any folder> <german-decimals.py>"""
import pathlib, re, sys
ns = {"__name__": "x"}; exec(open(sys.argv[2], encoding="utf-8").read().split("\ndef audit(")[0].split("\nmain()")[0], ns)
PAIR = re.compile(r"(?:\b(?:loc|lc|say|LocalizedCopy::new|World3dText::new|advisory_copy)|\b(?:echo|copy))\s*$"); shown = 0
for f in sorted(pathlib.Path(sys.argv[1]).rglob("*.rs")):
    if "🧪️tests" in str(f): continue
    t = f.read_text(encoding="utf-8")
    if "german_number(" not in t: continue
    flat = ns["masked"](t); found = ns["groups"](flat)
    for m in re.finditer(r"semio_s_plugin_norm_compliance::german_number\(", flat):
        at = m.start(); german = False
        for a, b, parts in sorted((g for g in found if g[0] < at < g[1]), key=lambda g: g[1] - g[0]):
            head = flat[max(0, a - 60):a]; parts = [p for p in parts if t[p[0]:p[1]].strip()]
            if len(parts) == 2 and (PAIR.search(head) or flat[a] == "(" and re.search(r"[,(=>]\s*$", head)):
                german = at >= parts[1][0]; break
            if re.search(r"\.german\s*$", head): german = True; break
            if len(parts) == 3 and flat[a] == "(" and re.search(r"=>\s*$", head): german = at >= parts[2][0]; break
        line = t[t.rfind("\n", 0, at) + 1:at]
        if not german and re.search(r"\blet (?:mut )?(?:\w*_de|de|german)\b|\bif (?:de|german) \{[^}]*$|\bde(?:\.push_str\(|: )|\|text: String\|", line): german = True
        if not german and re.search(r"let \w+ = \|(?:de|german)", line): german = True
        if not german:
            shown += 1; print(f.parent.name, t[:at].count("\n") + 1, "|", t[max(t.rfind("\n", 0, at), at - 170):at + 20].strip().replace("\n", " "))
print(shown, "to read")
