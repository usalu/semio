"""🔎 Which derived catalog noun makes each clip helper a rule-A offender; ticket-local probe."""
import importlib, json, sys
sys.path.insert(0, ".")
m = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🧪️tests.🐍️staffage_only")
allowed = m.CASES["rule_a"]["allowed"]
stop = set(m.CASES["rule_a"]["object_nouns"]["stop_words"])
slugs = m.catalog_slugs()
nouns = m.derived_nouns()
extra = m.CASES["rule_a"]["object_nouns"]["extra_nouns"]
print("extras now derived:", [e for e in extra if e in nouns])
out = {}
for path in m.clip_sources():
    for name, line in m.primitive_objects(path.read_text(encoding="utf-8")):
        key = f"{m.clip_key(path)}::{name}"
        if key in allowed:
            continue
        parts = [p for p in name.strip("_").split("_")]
        hit = [p for p in parts if p.rstrip("s") in nouns or p in nouns]
        src = {n: [s for s in slugs if n in m.head_nouns(s, stop)][:3] for n in hit}
        out[key] = src
for k, v in sorted(out.items()):
    print(k, v)
