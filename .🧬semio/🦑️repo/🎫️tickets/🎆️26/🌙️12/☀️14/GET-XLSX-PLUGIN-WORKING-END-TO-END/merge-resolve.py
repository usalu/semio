"""🤝️ Resolves the known overlaps of the stages `formulas` and `performance` after merge-stages.py; stops on any other conflict. Usage: merge-resolve.py <merged stage>"""
import os, re, sys

tree = sys.argv[1] + "/tree"
BLOCK = re.compile(r"<<<<<<< merged\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n", re.S)


def resolve(match):
    ours, _, theirs = match.groups()
    if "state: Default::default()" in ours and "settled:" in theirs:
        settled = re.search(r"settled: [A-Za-z]+::default\(\), ", theirs)[0]
        return ours.replace("budget:", settled + "budget:", 1)
    if "affected_array_formula_evaluations_in" in ours:
        return theirs.split("use semio")[0] + ours
    if "if !has_formula_cells(&next)" in theirs:
        return "    if !has_formula_cells(&next) { return mutations; }\n" + ours
    if "XlsxRecalculationOutcome" in ours and "fn has_formula_cells" in theirs:
        anchor = "apply_sequence(snapshot, &mutations).and_then("
        assert ours.count(anchor) == 1
        return ours.replace(anchor, "apply_sequence(snapshot, &mutations).filter(has_formula_cells).and_then(") + theirs
    raise SystemExit("unknown conflict:\n" + match[0][:600])


count = 0
for folder, _, names in os.walk(tree):
    for name in names:
        path = os.path.join(folder, name)
        data = open(path, "rb").read()
        if b"<<<<<<< merged\n" in data:
            text, found = BLOCK.subn(resolve, data.decode("utf-8"))
            assert "<<<<<<<" not in text and ">>>>>>>" not in text
            open(path, "w", encoding="utf-8").write(text)
            count += found
print("resolved", count)
