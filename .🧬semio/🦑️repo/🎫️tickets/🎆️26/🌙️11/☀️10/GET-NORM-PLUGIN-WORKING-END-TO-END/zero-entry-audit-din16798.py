"""Zero test of DIN EN 16798. For every number of every example it lists the rows that do not fail with the entry 0 although another value of the same entry makes them fail, and the rows an entry of 0 removes. Run from the repository root; it only reads."""
import copy, importlib.util, pathlib, sys
sys.dont_write_bytecode = True
ANY = next(pathlib.Path.cwd().glob("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any"))
spec = importlib.util.spec_from_file_location("names", ANY / "📚️examples/🧪️tests/🚦️names/🐍️.py")
names = importlib.util.module_from_spec(spec); spec.loader.exec_module(names)
SWEEP = (0.01, 0.1, 0.5, 0.8, 1, 1.25, 2, 5, 20, 1000)
OPEN = {"fail", "unverifiedBasis"}

def numbers(node, path=()):
    for key, value in node.items() if isinstance(node, dict) else enumerate(node) if isinstance(node, list) else ():
        if isinstance(value, float): yield path + (key,), value
        else: yield from numbers(value, path + (key,))

def at(document, field, value):
    changed = copy.deepcopy(document); node = changed
    for key in field[:-1]: node = node[key]
    node[field[-1]] = value
    return names.verdicts(changed)

count, skipped = 0, []
for path in sorted(ANY.glob("🖼️assets/*/*.dsl.semio")):
    document = names.parse(path.read_text(encoding="utf-8"))
    for annex in ("de", "en"):
        document["annex"] = annex
        for field, value in numbers(document):
            count += 1
            zero = at(document, field, 0.0)
            others = []
            for factor in SWEEP:
                try: others.append(at(document, field, (value or 1.0) * factor))
                except (IndexError, ArithmeticError, TypeError) as error: skipped.append((field[-1], type(error).__name__))
            silent = sorted(row for row, word in zero.items() if word not in OPEN and any(other.get(row) == "fail" for other in others))
            gone = sorted(row for row in names.verdicts(document) if row not in zero)
            named = sorted(row for row, word in zero.items() if word in OPEN and any(other.get(row) not in OPEN for other in others))
            if silent or gone: print(annex, path.parent.name, field[-1], "| silent", {row: zero[row] for row in silent}, "| gone", gone, "| open or failing", named)
print("numbers", count, "| values outside the oracle:", sorted(set(skipped)))
