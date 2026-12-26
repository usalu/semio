"""👯️ Exit 1 when a clone imports a name twice in one list of the root file of semio-framework, which stops every crate: python3 fleet-twice.py <clone of .cache/native-mcp>"""
import collections, re, sys

text = open(f"/Users/ueli/Documents/semio/.cache/native-mcp/{sys.argv[1]}/🧰️framework/📦️packages/🦀️rust/🦀️.rs", encoding="utf8").read()
twice = [name for body in re.findall(r"use [\w:]+::\{([^{}]*)\};", text) for name, count in collections.Counter(part.strip() for part in body.split(",") if part.strip()).items() if count > 1]
print(sys.argv[1], twice or "no name twice")
sys.exit(1 if twice else 0)
