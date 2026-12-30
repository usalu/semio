"""🗣️ Lists the places of one norm where one text serves both languages: calculation steps built once and copies of the same value; reading only.

`python3 -I step-languages.py <norm>` from the repository root. `english` holds English words, `number` formats a decimal, `words?` is another text.
"""
import os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = open(os.path.join(HERE, "german-decimals.py"), encoding="utf-8").read()
exec(TOOL[:TOOL.index("def audit(")])
ENGLISH = re.compile(r"\b(?:vs|demand|resistance|when|with|without|limit|the|of|is|are|at|not|and|for|per|required|only|from|check|load|than|no|by|see|assumed|taken)\b", re.I)
CALL = re.compile(r"\.(steps?)\s*\(|\b(?:loc|LocalizedCopy::new|World3dText::new)\s*\(")


def single(folder):
    """🪪️ Functions of the folder that take one calculation text for both languages, with its position."""
    found = {}
    for d, ds, fs in os.walk(folder):
        for f in (x for x in fs if x.endswith(".rs")):
            for m in re.finditer(r"\bfn (\w+)\(([^()]*)\)", open(os.path.join(d, f), encoding="utf-8").read()):
                names = [part.split(":")[0].strip() for part in m.group(2).split(",") if ":" in part]
                at = [k for k, n in enumerate(names) if n in ("steps", "how", "calc", "working")]
                if len(at) == 1 and not any(n.endswith("_de") for n in names):
                    found[m.group(1)] = at[0]
    return found


def main():
    home = os.path.join(ROOT, "✏️s/🔌️plugins/📕️norm/🗿️artifacts")
    folder = os.path.join(home, next(n for n in os.listdir(home) if n.endswith(sys.argv[1])))
    found, one = [], single(folder)
    call = re.compile(CALL.pattern + (rf"|\b({'|'.join(one)})\s*\(" if one else ""))
    for d, ds, fs in os.walk(folder):
        ds[:] = [x for x in ds if x not in ("node_modules", "target", "🗑️generated", "🧪️tests", "🔮️oracles")]
        for f in fs:
            if not f.endswith(".rs"):
                continue
            path = os.path.join(d, f)
            source = open(path, encoding="utf-8").read()
            flat = masked(source)
            pairs = groups(flat)
            for m in call.finditer(flat):
                open_at = m.end() - 1
                end, parts = next(((e, p) for s, e, p in pairs if s == open_at), (None, []))
                args = [source[a:b].strip() for a, b in parts if source[a:b].strip()]
                named = m.group(2) if one else None
                if named:
                    if len(args) <= one[named] or re.search(r"\bfn\s+$", source[max(0, m.start() - 8):m.start()]):
                        continue
                    text = literal(args[one[named]])
                    args = [args[one[named]]]
                elif m.group(1):
                    if len(args) != 1 or re.match(r"\s*\.steps_de\s*\(", source[end:end + 80]) or m.group(1) == "step" and "🎬️scene" in path:
                        continue
                    text = literal(args[0])
                else:
                    bare = [re.sub(r"^&|\.clone\(\)$|\.to_string\(\)$", "", a) for a in args]
                    if len(bare) != 2 or bare[0] != bare[1]:
                        continue
                    text = literal(args[0])
                if text is not None and not re.search(r"[A-Za-z]{2}|\{", text):
                    continue
                words = re.sub(r"\{[^{}]*\}", " ", text or "")
                kind_of = "english" if ENGLISH.search(words) else "number" if text is None or decimals(text) else "words?" if re.search(r"[A-Za-z]{4}", words) else None
                if kind_of:
                    where = f"{os.path.relpath(path, folder).split('✳️any/')[-1]}:{source.count(chr(10), 0, m.start()) + 1}"
                    found.append((kind_of, where, "step" if m.group(1) or named else "copy", (text if text is not None else args[0])[:100]))
    count = {k: sum(1 for x in found if x[0] == k) for k in ("english", "number", "words?")}
    print(f"{sys.argv[1]}: {len(found)} places ({count})")
    for row in sorted(found):
        print("  ", *row)


main()
