"""➕️ Copies one path package entry from a current Cargo.lock into others that lack it: lock-add-package.py <source lock> <package> <lock>..."""
import re
import sys

source, name, *targets = sys.argv[1:]
split = re.compile(r"(?m)^(?=\[\[package\]\]$)")
key = lambda block: re.search(r'name = "([^"]+)"', block)[1]
entry = next(block for block in split.split(open(source).read())[1:] if key(block) == name).rstrip("\n") + "\n\n"
for target in targets:
    head, *blocks = split.split(open(target).read())
    if any(key(block) == name for block in blocks):
        continue
    at = next((i for i, block in enumerate(blocks) if key(block) > name), len(blocks))
    if at == len(blocks):
        blocks[-1] = blocks[-1].rstrip("\n") + "\n\n"
    blocks.insert(at, entry)
    open(target, "w").write(head + "".join(blocks).rstrip("\n") + "\n")
    print("added to", target[-60:])
