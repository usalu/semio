"""🕳️ Places in drawing, window and handle code of a norm that drop an error of a fallible norm function; reading only.

`python3 -I rustB-dropped-errors.py <norm>...` from the repository root.
"""
import os, re, sys

HOME = os.path.join(os.getcwd(), "✏️s/🔌️plugins/📕️norm/🗿️artifacts")
PLACES = ("🎬️scene", "✏️editor", "👁️viewer", "🪟️", "🖐️handcrafted")
DROPS = re.compile(r"\.ok\(\)|Result::ok|\blet\s+Ok\s*\(|\bif\s+let\s+Ok\s*\(|\bwhile\s+let\s+Ok\s*\(|\.unwrap_or_default\(\)|\.unwrap_or(?:_else)?\(|\bErr\(_\)\s*=>|\bOk\([^)]*\)\s*=>[^\n]*\n[^\n]*\b_\s*=>")
FALLIBLE = re.compile(r"\bfn\s+(\w+)\s*(?:<[^{;()]*>)?\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)\s*->\s*([^{;]*\bResult\b[^{;]*)", re.S)
PLAIN = {"parse", "from_str", "from_value", "to_string", "try_from", "try_into", "new", "from", "write", "get", "read", "decode", "encode", "into_iter", "from_utf8"}


def files(folder):
    for d, ds, fs in os.walk(folder):
        ds[:] = [x for x in ds if x not in ("node_modules", "target", "🗑️generated", "🔮️oracles") and "🧪️" not in x]
        yield from (os.path.join(d, f) for f in fs if f.endswith(".rs"))


def statement(source, at, end):
    """✂️ The statement around a drop: from the last boundary before it to the first one after it."""
    depth, start = 0, at
    while start > 0:
        c = source[start - 1]
        depth += c in ")]"
        depth -= c in "(["
        if depth <= 0 and c in ";{}" or depth < -2:
            break
        start -= 1
    stop = min((i for i in (source.find(";", end), source.find("else", end), source.find("{", end)) if i >= 0), default=end + 120)
    return source[start:min(stop, end + 200)]


def main():
    for norm in sys.argv[1:]:
        folder = os.path.join(HOME, next(n for n in os.listdir(HOME) if n.endswith(norm)))
        texts = {p: open(p, encoding="utf-8").read() for p in files(folder)}
        fallible = {name: set() for name in ("evaluate_outcomes", "evaluate_standalone", "evaluate_design_case")}
        for path, text in texts.items():
            for m in FALLIBLE.finditer(text):
                fallible.setdefault(m.group(1), set()).add(" ".join(m.group(2).split())[:60])
        drawing = {path: text for path, text in texts.items() if any(place in path for place in PLACES)}
        used = set(re.findall(r"\b(\w+)\s*(?:::<[^>()]*>)?\(", "\n".join(drawing.values())))
        hits = []
        for path, text in texts.items():
            direct = path in drawing
            code = re.sub(r"//[^\n]*", lambda m: " " * len(m.group(0)), text)
            cut = code.find("#[cfg(test)]\nmod ")
            for m in DROPS.finditer(code[:cut] if cut > 0 else code):
                around = statement(code, m.start(), m.end())
                called = [n for n in re.findall(r"\b(\w+)\s*(?:::<[^>()]*>)?\(", around) if n in fallible and n not in PLAIN]
                if called and not direct:
                    signatures = re.findall(r"\bfn\s+(\w+)[^{;]*?(?:->\s*([^{;]*?))?\s*(?:where[^{]*)?\{", code[:m.start()])
                    name, returned = signatures[-1] if signatures else ("", "Result")
                    called = [] if "Result" in returned or name not in used else called + [f"via {name}"]
                if called:
                    line = text.count("\n", 0, m.start()) + 1
                    hits.append((path.split("✳️any/")[-1], line, ",".join(dict.fromkeys(called)), " ".join(around.split())[:200]))
        print(f"== {norm}: {len(hits)}")
        for hit in sorted(set(hits)):
            print(f"  {hit[0]}:{hit[1]} [{hit[2]}] {hit[3]}")


main()
