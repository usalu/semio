"""🔎️ Lists per design case the inputs its evaluator reads but the catalogue entry does not offer, and every reader that falls back to a value. Usage from the repository root: python3 -B design-case-hidden-defaults.py <norm folder part, e.g. en1996> [root]. Exit 1 when something is listed, 2 when no entry was found."""
import pathlib, re, sys

norm, root = sys.argv[1], pathlib.Path(sys.argv[2] if len(sys.argv) > 2 else ".")
SHARED = {"group": ["group"], "gamma_m": ["gamma_m"], "material": ["material"], "mortar": ["mortar"]}
sources = {path: path.read_text(encoding="utf-8") for path in sorted(root.glob(f"✏️s/🔌️plugins/📕️norm/🗿️artifacts/*{norm}/**/*catalogue*/**/🦀️.rs")) if "🧪️tests" not in path.parts}
entries, bodies = {}, {}
for text in sources.values():
    for found in re.finditer(r'\bid: "([^"]+)".*?inputs: &\[(.*?)\].*?eval: (\w+)', text, re.S):
        entries[found[1]] = (re.findall(r'"([^"]+)"', found[2]), found[3])
    for found in re.finditer(r"\nfn (\w+)\((\w+): &Case\) -> [^{]+\{(.*?)\n\}", text, re.S):
        bodies[found[1]] = (found[2], found[3])
listed = 0
for entry, (offered, evaluator) in sorted(entries.items()):
    case, body = bodies.get(evaluator, ("c", ""))
    if not body:
        print(f"{entry}: evaluator {evaluator} not found, read it by hand")
        listed += 1
        continue
    read = set(re.findall(rf'\b{case}\.(?:n|s|v|o|so|opt)\("(\w+)"', body))
    read |= {key for helper, keys in SHARED.items() if f"{case}.{helper}()" in body for key in keys}
    fallback = sorted(set(re.findall(rf'\b{case}\.(?:o|so)\("(\w+)"', body)) | set(re.findall(rf'\b{case}\.\w+\("(\w+)"\)(?:\.ok\(\))?\.unwrap_or', body)))
    for text, keys in (("reads but does not offer", sorted(read - set(offered))), ("replaces when empty", fallback)):
        if keys:
            listed += 1
            print(f"{entry} {evaluator}: {text} {', '.join(keys)}")
print(f"{norm}: {len(entries)} entries, {listed} lines")
sys.exit(2 if not entries else 1 if listed else 0)
