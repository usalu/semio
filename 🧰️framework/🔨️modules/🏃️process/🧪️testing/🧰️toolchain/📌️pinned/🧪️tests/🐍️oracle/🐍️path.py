"""Independent Python oracle (standard library only) of the search path of a test run: the directories of the bound binaries, in order and without repeats, go in front of the inherited path with the separator and the key of the platform (`ntpath` and `posixpath` are the reference implementations of the two path syntaxes). Prints one answer per case of the fixture."""
import json
import ntpath
import os
import posixpath

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "..", "🧫️fixtures", "🔣️.json"), encoding="utf-8"))["pathCases"]


def play(case):
    windows = case["platform"] == "win32"
    module, separator = (ntpath, ";") if windows else (posixpath, ":")
    directories = []
    for binary in case["bound"].values():
        folder = module.dirname(binary)
        if folder not in directories:
            directories.append(folder)
    if not directories:
        return {}
    keys = [name for name in case["environment"] if (name.lower() == "path" if windows else name == "PATH")]
    key = keys[0] if keys else ("Path" if windows else "PATH")
    inherited = case["environment"].get(key, "")
    return {key: separator.join(directories + ([inherited] if inherited else []))}


print(json.dumps([play(case) for case in FIX], ensure_ascii=False))
