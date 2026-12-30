"""🗣️ Judges the typed refusals of EN 1998 by reading: every input an evaluator reads or names is declared by each entry that calls it, and no German sentence reads as English. usage: python3 -I refusal-fields.py <✳️any folder>"""
import re, sys, pathlib
C = pathlib.Path(sys.argv[1]) / "🧬️schema/📐️formulas/📇️catalogue"
catalogue = (C / "🦀️.rs").read_text(); bodies = {}
for f in [C / "🧮️evaluators/🦀️.rs", *(C / "🧮️evaluators").rglob("*.rs")]:
    if "tests" in str(f): continue
    module = f.stem.replace("-", "_") if f.name != "🦀️.rs" else ("retrofit" if "retrofit" in str(f) else "evaluators"); t = f.read_text()
    for m in re.finditer(r"^(?:pub )?fn (\w+)(?:<[^>]*>)?\((?:.|\n)*?\n}\n", t, re.M): bodies[(module, m[1])] = m[0]
def keys(module, name, seen):
    if (module, name) in seen or (module, name) not in bodies: return set()
    seen.add((module, name)); b = bodies[(module, name)]
    out = set(re.findall(r'q\.[nt]\(\s*"(\w+)"\)', b))
    for m in re.finditer(r'(?:Refusal::\w+|q\.refuse)\(', b):
        d, i = 1, m.end()
        while d and i < len(b): d += (b[i] == "(") - (b[i] == ")"); i += 1
        for g in re.findall(r'&\[([^\]]*)\]', b[m.end():i]): out |= set(re.findall(r'"(\w+)"', g))
    for g in re.findall(r"for (?:\(\w+, key\)|key) in \[(.*?)\] ?\{", b): out |= set(re.findall(r'"([a-z]\w+)"', g))
    for call in set(re.findall(r"\b([a-z]\w+)\(", b)): out |= keys(module, call, seen)
    return out
faults, entries = [], 0
for m in re.finditer(r'Entry \{ id: "([^"]+)".*?inputs: &\[(.*?)\], eval: ([\w:]+)', catalogue, re.S):
    declared = set(re.findall(r'"(\w+)"', m[2])); path = m[3].split("::"); name = path[-1]; module = path[-2] if len(path) > 1 else "evaluators"
    if (module, name) not in bodies:
        found = [k for k in bodies if k[1] == name and name != "evaluate"]
        if not found: faults.append(f"{m[1]}: {m[3]} not found"); continue
        module = found[0][0]
    entries += 1; read = keys(module, name, set())
    if not read and re.search(r"q\.[nt]\([^)]*\)+\?", bodies[(module, name)]): faults.append(f"{m[1]}: {m[3]} reads nothing")
    faults += [f"{m[1]}: {k} is not declared" for k in sorted(read - declared)]
text = "\n".join(bodies.values()); english = "the and of for not with is are to must missing input exceeds check value unknown required should than from which does has have below above enter confirm select".split()
sentences = [m[2] for m in re.finditer(r'(?:Refusal::(?:new|not_applicable)|q\.refuse)\([^"]*"en1998[^"]*",(?:(?!Refusal::|q\.refuse).)*?&?(?:format!\()?"((?:[^"\\]|\\.)*)"\)?,\s*&?(?:format!\()?"((?:[^"\\]|\\.)*)"', text, re.S)]
faults += [f"English in German: {s}" for s in sentences if any(w in english for w in re.findall(r"[a-zäöüß]+", s.lower()))]
print(f"{entries} entries, {len(sentences)} German sentences, {len(faults)} faults"); print("\n".join(faults))
