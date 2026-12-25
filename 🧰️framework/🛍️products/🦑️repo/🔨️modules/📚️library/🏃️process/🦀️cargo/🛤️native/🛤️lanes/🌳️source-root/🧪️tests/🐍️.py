#!/usr/bin/env python3
"""🌳️ Independent oracle of the source tree of a Cargo launch (standard library only): the checkout that holds the manifest, when it is not inside the repository. usage: python3 -I 🐍️.py   prints one source root or `-` per row of the fixture."""
import os
from pathlib import PurePosixPath as P


def root(repository, current, words, checkouts):
    words = words.split(" ")
    words = words[:words.index("--")] if "--" in words else words
    manifest = None
    for at, word in enumerate(words):
        if word == "--manifest-path":
            manifest = words[at + 1]
        elif word.startswith("--manifest-path="):
            manifest = word.split("=", 1)[1]
    folder = P(os.path.normpath(os.path.join(current, manifest))).parent if manifest else P(current)
    if folder == P(repository) or P(repository) in folder.parents:
        return "-"
    found = [at for at in [folder, *folder.parents] if str(at) in checkouts.split(",")]
    return str(found[0] if found else folder)


HERE = os.path.dirname(os.path.abspath(__file__))
for row in open(os.path.join(HERE, "🧫️fixtures", "roots.tsv"), encoding="utf8").read().splitlines():
    print(root(*row.split("\t")[:4]))
