"""Input of the ticket: converts the test files that reach for a Python by name or by the silent `testPythonV1` fallback to `requireTestToolV1("python")`, the pinned interpreter of the repository.

usage: require-pinned-python.py scan            writes the sorted candidate list
       require-pinned-python.py apply N SIZE    converts batch N (0-based) of SIZE files from the list
       require-pinned-python.py leftovers       prints what still names a Python by hand

Every file is read again right before it is written; a file that changed between the read and the write is skipped and reported, so concurrent edits are never overwritten. Standard library only."""
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
HERE = os.path.dirname(os.path.abspath(__file__))
LIST = os.path.join(HERE, "🗑️generated", "pinned-python-files.txt")
MODULE = os.path.join(ROOT, "🧰️framework", "🔨️modules", "🏃️process", "📦️packages", "🟦️typescript", "🧪️testing", "🧰️toolchain", "🟦️.ts")
SKIP = {os.path.realpath(MODULE), os.path.realpath(os.path.join(os.path.dirname(MODULE), "..", "..", "..", "..", "🧪️testing", "🧰️toolchain", "🟦️.ts"))}
SKIP_DIRS = ("🧪️testing/🧰️toolchain/",)
EXT = (".ts", ".mts", ".tsx")
IGNORED = {"node_modules", ".git", ".cache"}
NEW = "requireTestPythonV1"
STR = r'(?:"[^"\\\n]*"|\'[^\'\\\n]*\'|`[^`\\]*`)'

CHAIN = re.compile(r'testPythonV1\(\)\s*(?:\?\?\s*Bun\.which\("python3?"\)\s*)*\?\?\s*(?:"python3?"|Bun\.which\("python3?"\))(?:\s*\?\?\s*(?:"python3?"|Bun\.which\("python3?"\)))*')
WHICH = re.compile(r'Bun\.which\("python3?"\)(?:\s*\?\?\s*(?:Bun\.which\("python3?"\)|"python3?"))*')
ENVIRONMENT = re.compile(r'process\.env\.SEMIO_(?:TEST_|TOOL_)?PYTHON(?:_BINARY)?\s*\?\?\s*"python3?"|withProvisionedPythonV1\((?:[^()]|\([^()]*\))*\)\.SEMIO_PYTHON\s*\?\?\s*"python3?"')
SYSTEM = re.compile(r'(?<=[(\[,])\s*"/usr/bin/python3"(?=\s*,)')
FINDERS = (
    re.compile(r'\[(?:"python3",\s*"python"|requireTestPythonV1\(\),\s*"python"(?:,\s*"py")?)\]\.find\(name=>spawnSync\(name,\[[^\]]*\]\)\.status===0\)(?:\s*\?\?\s*"python3")?'),
    re.compile(r'\(\(\)=>\{try\{return spawnSync\(requireTestPythonV1\(\),\["-I","-c","print\(1\)"\]\)\.status===0\?"python3":"python";\}catch\{return"python";\}\}\)\(\)'),
    re.compile(r'\(\(\)=>\{for\(const name of \["python3","python"\]\)(?:\{)?(?:const run=)?spawnSync\(name,\["--version"\]\)(?:;if\(run\.status===0\)|\.status===0\)|\.status===0\))?return name;\}?return undefined;\}\)\(\)'),
    re.compile(r'\(\(\)=>\{for\(const name of \["python3","python"\]\)if\(spawnSync\(name,\["--version"\]\)\.status===0\)return name;return undefined;\}\)\(\)'),
)
PLATFORM = re.compile(r'process\.platform\s*===\s*"win32"\s*\?\s*"python"\s*:\s*"python3"')
FIRST = re.compile(r'((?:spawnSync|spawn\w*|execFileSync|execFile|execSync|exec|run|runSync|\w*Spawn\w*|\w*Command\w*|\w*Owned\w*)\(\s*\[?\s*)"python3"(?=\s*[,\]])')
GUARD_LINE = re.compile(r'^[ \t]*' + r'\bif\s*\(\s*(?:!\s*python|python\s*===\s*(?:null|undefined))\s*\)\s*throw\s+(?:new\s+)?Error\(' + STR + r'\)[ \t]*;?' + r'[ \t]*\n', re.M)
EARLY_LINE = re.compile(r'^[ \t]*if\s*\(\s*(?:!\s*python|python\s*===\s*(?:null|undefined))\s*\)\s*return\s*;[ \t]*\n', re.M)
EARLY = re.compile(r'\bif\s*\(\s*(?:!\s*python|python\s*===\s*(?:null|undefined))\s*\)\s*return\s*;')
SKIP_IF = re.compile(r'\.skipIf\(\s*(?:!\s*python|python\s*===\s*(?:null|undefined))\s*\)\(')
GUARD = re.compile(r'\bif\s*\(\s*(?:!\s*python|python\s*===\s*(?:null|undefined))\s*\)\s*throw\s+(?:new\s+)?Error\(' + STR + r'\)[ \t]*;?')
IMPORT = re.compile(r'import\s*\{([^}]*)\}\s*from\s*("[^"]*🧰️toolchain/🟦️\.ts"|\'[^\']*🧰️toolchain/🟦️\.ts\')')


def is_test(path):
    return "🧪️" in path or ".test." in path or "/tests/" in path


def is_candidate(path, text):
    if not path.endswith(EXT) or any(part in IGNORED for part in path.split(os.sep)):
        return False
    if any(skip in path.replace(os.sep, "/") for skip in SKIP_DIRS) or os.path.realpath(path) in SKIP:
        return False
    if "🎫️tickets" in path:
        return False
    if "testPythonV1" in text:
        return True
    if not is_test(path):
        return False
    return bool(re.search(r'"(?:/usr/bin/)?python3?"', text) or 'Bun.which("python' in text)


def scan():
    found = []
    for base, dirs, files in os.walk(ROOT):
        dirs[:] = [name for name in dirs if name not in IGNORED]
        for name in files:
            path = os.path.join(base, name)
            if not name.endswith(EXT):
                continue
            try:
                text = open(path, encoding="utf8").read()
            except (OSError, UnicodeDecodeError):
                continue
            if is_candidate(path, text):
                found.append(os.path.relpath(path, ROOT))
    found.sort()
    os.makedirs(os.path.dirname(LIST), exist_ok=True)
    open(LIST, "w", encoding="utf8").write("\n".join(found) + "\n")
    print(len(found), "candidates")


def relative_import(path):
    target = os.path.relpath(MODULE, os.path.dirname(path)).replace(os.sep, "/")
    return target if target.startswith(".") else "./" + target


def convert(path, text):
    out = CHAIN.sub(NEW + "()", text)
    out = out.replace("testPythonV1()!", NEW + "()")
    out = re.sub(r'\btestPythonV1\b', NEW, out)
    if is_test(path) or NEW in out:
        for finder in FINDERS:
            out = finder.sub(NEW + "()", out)
        out = SYSTEM.sub(NEW + "()", out)
        out = ENVIRONMENT.sub(NEW + "()", out)
        out = PLATFORM.sub(NEW + "()", out)
        out = WHICH.sub(NEW + "()", out)
        out = FIRST.sub(lambda m: m.group(1) + NEW + "()", out)
    out = GUARD_LINE.sub("", out)
    out = EARLY_LINE.sub("", out)
    out = EARLY.sub("", out)
    out = SKIP_IF.sub("(", out)
    out = GUARD.sub("", out)

    def dedupe(match):
        names = []
        for name in (part.strip() for part in match.group(1).split(",")):
            if name and name not in names:
                names.append(name)
        if len(names) == len([part for part in match.group(1).split(",") if part.strip()]):
            return match.group(0)
        return "import {" + ", ".join(names) + "} from " + match.group(2)

    out = IMPORT.sub(dedupe, out)
    declared = re.search(r'\{[^}]*\b' + NEW + r'\b[^}]*\}\s*(?:=\s*await\s+import|from)', out)
    if NEW + "(" in out and not declared:
        line = 'import {' + NEW + '} from "' + relative_import(path) + '";\n'
        imports = list(re.finditer(r'^import\b[^;]*;[ \t]*\n', out, re.M))
        position = imports[-1].end() if imports else 0
        out = out[:position] + line + out[position:]
    return out


def apply(batch, size):
    names = open(LIST, encoding="utf8").read().split()
    chosen = names[batch * size:(batch + 1) * size]
    changed = skipped = untouched = 0
    for name in chosen:
        path = os.path.join(ROOT, name)
        try:
            before = os.stat(path).st_mtime_ns
            text = open(path, encoding="utf8").read()
        except OSError:
            print("gone", name)
            continue
        out = convert(path, text)
        if out == text:
            untouched += 1
            continue
        try:
            text2 = open(path, encoding="utf8").read()
            if os.stat(path).st_mtime_ns != before or text2 != text:
                print("changed meanwhile, skipped", name)
                skipped += 1
                continue
        except OSError:
            continue
        open(path, "w", encoding="utf8").write(out)
        changed += 1
    print("batch", batch, "files", len(chosen), "changed", changed, "unchanged", untouched, "skipped", skipped)
    open(os.path.join(HERE, "🗑️generated", "pinned-python-batch-%02d.txt" % batch), "w", encoding="utf8").write("\n".join(chosen) + "\n")


def blanks():
    import subprocess
    for name in open(LIST, encoding="utf8").read().split():
        path = os.path.join(ROOT, name)
        try:
            text = open(path, encoding="utf8").read()
        except OSError:
            continue
        pattern = re.compile(r'^[ \t]+$', re.M)
        now = len(pattern.findall(text))
        if now == 0:
            continue
        head = subprocess.run(["git", "show", "HEAD:" + name], cwd=ROOT, capture_output=True, text=True).stdout
        if now > len(pattern.findall(head)):
            out = re.sub(r'^[ \t]+\n', "", text, flags=re.M)
            if out != text and out.count("\n") == text.count("\n") - now:
                open(path, "w", encoding="utf8").write(out)
                print("cleaned", name)


def leftovers():
    names = open(LIST, encoding="utf8").read().split()
    pattern = re.compile(r'testPythonV1|"python3?"|Bun\.which\("python')
    for name in names:
        try:
            text = open(os.path.join(ROOT, name), encoding="utf8").read()
        except OSError:
            continue
        for number, line in enumerate(text.split("\n"), 1):
            if pattern.search(line):
                print("%s:%d: %s" % (name, number, line.strip()[:160]))


if __name__ == "__main__":
    command = sys.argv[1]
    if command == "scan":
        scan()
    elif command == "apply":
        apply(int(sys.argv[2]), int(sys.argv[3]))
    elif command == "blanks":
        blanks()
    elif command == "leftovers":
        leftovers()
