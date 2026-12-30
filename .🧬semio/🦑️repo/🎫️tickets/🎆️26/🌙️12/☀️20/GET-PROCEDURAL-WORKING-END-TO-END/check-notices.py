"""Checks every notice table of procedural and flow in <root> against the framework's four rules without a compiler."""
import re, sys, pathlib, collections
seen = collections.defaultdict(list)
for base in ("✏️s/🔌️plugins/🌀️procedural", "✏️s/🔌️plugins/🌊️flow"):
    files = [f for f in pathlib.Path(sys.argv[1], base).rglob("*.rs") if "🧪️tests" not in str(f)]
    text = {f: f.read_text(encoding="utf-8") for f in files}
    const = {n: v for t in text.values() for n, v in re.findall(r'const (\w+): &(?:\'static )?str = "([^"]+)"', t)}
    for f, t in text.items():
        for code, en, de in re.findall(r'\(\s*("[^"]+"|[\w:]+)\s*,\s*(?:[\w:]+::)?LocalizedLabel::native\(\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"', t):
            name = code.strip('"') if code[0] == '"' else const.get(code.split("::")[-1], "?" + code)
            names = lambda s: set(re.findall(r'\{([^{}]*)\}', s))
            app = "3d" if "generation3d" in str(f) else "2d" if "generation2d" in str(f) else "flow"
            if names(en) != names(de) or not en.strip() or not de.strip(): print("PLACEHOLDER/EMPTY", app, name, en, de)
            if (name.count(".") >= 1 or name[0] == "?") and not re.fullmatch(r'[a-z][a-z0-9]*(-[a-z0-9]+)*(\.[a-z][a-z0-9]*(-[a-z0-9]+)*){2,}', name): print("CODE?", app, name)
            seen[(app, name)].append(str(f)[-60:])
print("labels", sum(map(len, seen.values()))); [print("TWICE", k, v) for k, v in seen.items() if len(v) > 1 and "." in k[1]]
