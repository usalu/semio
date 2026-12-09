import sys, pathlib, importlib.util
L = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/⚖️compliance/🧪️tests/🧱️source-budget"
spec = importlib.util.spec_from_file_location("sb", L + "/🐍️.py"); sb = importlib.util.module_from_spec(spec); spec.loader.exec_module(sb)
root = pathlib.Path(sys.argv[1])
for name, where, use in sb.crates(root):
    if "en1998-model" in name: print(name, use, {k: round(use[k]/sb.LIMITS[k], 3) for k in use})
