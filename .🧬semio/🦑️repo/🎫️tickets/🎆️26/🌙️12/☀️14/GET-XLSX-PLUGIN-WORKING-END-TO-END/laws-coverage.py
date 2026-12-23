"""🧮️ Lists every test of the XLSX Cargo packages that no run-built.sh log shows as run.

Usage: python -I laws-coverage.py <overlay> [minutes back] [--packages]
Reads `🗑️generated/laws-*.log` next to this script (only those changed in the last <minutes back>, default all).
Exit 0 only if every test ran or is `#[ignore]`d with a reason.
"""

import os
import re
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ATTRIBUTE = re.compile(r"^\s*#\[(?:[\w:]+::)?(?:test|async_test)\b")
IGNORED = re.compile(r"^\s*#\[ignore(?:\s*=\s*\"([^\"]*)\")?")
FUNCTION = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+(\w+)")
MODULE = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*(;|\{)")
PATH = re.compile(r"#\[path\s*=\s*\"([^\"]+)\"\]")
NAME = re.compile(r'^name\s*=\s*"([^"]+)"', re.M)


def read(path):
    with open(path, encoding="utf-8") as file:
        return file.read()


def section(manifest, header):
    """📑️ The bodies of every `[header]` or `[[header]]` table of a manifest."""
    return re.findall(r"^\[\[?" + header + r"\]\]?\s*\n(.*?)(?=^\[|\Z)", manifest, re.M | re.S)


def units(manifest_path):
    """🎯️ The package name and its test programs: (program, root source file)."""
    manifest, folder = read(manifest_path), os.path.dirname(manifest_path)
    package = NAME.search(section(manifest, "package")[0]).group(1)
    found = []
    library = (section(manifest, "lib") or [""])[0]
    source = re.search(r'^path\s*=\s*"([^"]+)"', library, re.M)
    source = os.path.normpath(os.path.join(folder, source.group(1) if source else "src/lib.rs"))
    if os.path.exists(source):
        named = NAME.search(library)
        found.append((named.group(1) if named else package.replace("-", "_"), source))
    for table in section(manifest, "test"):
        name, path = NAME.search(table), re.search(r'^path\s*=\s*"([^"]+)"', table, re.M)
        if name and path:
            found.append((name.group(1), os.path.normpath(os.path.join(folder, path.group(1)))))
    return package, found


def tests(root):
    """🧪️ Every test function reachable from a root source file: {name: ignore reason or None}, `""` for no reason."""
    found, seen, queue = {}, set(), [(root, True)]
    while queue:
        path, is_root = queue.pop()
        if path in seen or not os.path.exists(path):
            continue
        seen.add(path)
        folder, stem = os.path.dirname(path), os.path.basename(path)[:-3]
        owned = folder if is_root or stem in ("mod", "🦀️") else os.path.join(folder, stem)
        inline, depth, attribute, ignore, redirect = [], 0, False, None, None
        for line in read(path).split("\n"):
            bare = re.sub(r'"(?:\\.|[^"\\])*"|//.*', '""', line)
            moved = PATH.search(line)
            if moved:
                redirect = moved.group(1)
            module = MODULE.match(PATH.sub("", line).strip() if moved else line)
            if module:
                name, kind = module.group(1), module.group(2)
                nested = os.path.join(owned, *[entry[0] for entry in inline])
                if kind == ";":
                    if redirect:
                        candidates = [os.path.join(nested if inline else folder, redirect), os.path.join(folder, redirect)]
                    else:
                        candidates = [os.path.join(nested, name + ".rs"), os.path.join(nested, name, "mod.rs")]
                    for candidate in map(os.path.normpath, candidates):
                        if os.path.exists(candidate):
                            queue.append((candidate, bool(redirect)))
                            break
                else:
                    inline.append((redirect or name, depth))
                redirect = None
            if ATTRIBUTE.match(line):
                attribute = True
            skipped = IGNORED.match(line)
            if skipped:
                ignore = skipped.group(1) or ""
            function = FUNCTION.match(line)
            if function:
                if attribute:
                    found[function.group(1)] = ignore
                attribute, ignore = False, None
            depth += bare.count("{") - bare.count("}")
            while inline and depth <= inline[-1][1] and "}" in bare:
                inline.pop()
    return found


def ran(minutes):
    """🏃️ (program, test function) pairs the logs show with a verdict."""
    out, found = os.path.join(HERE, "🗑️generated"), set()
    for name in os.listdir(out):
        path = os.path.join(out, name)
        if not (name.startswith("laws-") and name.endswith(".log")) or (minutes and time.time() - os.path.getmtime(path) > minutes * 60):
            continue
        program = None
        with open(path, encoding="utf-8", errors="replace") as file:
            for line in file:
                running = re.match(r"\s+Running \S+ \(/out/(.+)-[0-9a-f]+\)", line)
                if running:
                    program = running.group(1)
                    continue
                verdict = re.match(r"test (\S+)(?: - should panic)? \.\.\. ", line)
                if verdict and program:
                    found.add((program, verdict.group(1).rsplit("::", 1)[-1]))
                late = re.match(r"test result:|^failures:$", line)
                if late:
                    continue
    return found


def main():
    arguments = [argument for argument in sys.argv[1:] if argument != "--packages"]
    base = os.path.join(arguments[0], "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
    executed = ran(int(arguments[1]) if len(arguments) > 1 else 0)
    missing, packages, total, ignored = [], {}, 0, 0
    for folder, folders, names in os.walk(base):
        folders[:] = [name for name in folders if name not in ("node_modules", "target", "🗑️generated")]
        if "Cargo.toml" not in names or "[package]" not in read(os.path.join(folder, "Cargo.toml")):
            continue
        package, programs = units(os.path.join(folder, "Cargo.toml"))
        for program, source in programs:
            for function, reason in tests(source).items():
                packages.setdefault(package, set()).add(program)
                total += 1
                if (program, function) in executed:
                    continue
                if reason:
                    ignored += 1
                    continue
                missing.append((package, program, function))
    if "--packages" in sys.argv:
        print(" ".join(sorted(packages)))
        return 0
    for entry in sorted(missing):
        print("never ran  %s  %s  %s" % entry)
    by_package = {}
    for package, _, _ in missing:
        by_package[package] = by_package.get(package, 0) + 1
    for package, count in sorted(by_package.items(), key=lambda item: -item[1]):
        print(f"{count:5}  {package}")
    print(f"{total} tests in {len(packages)} packages with tests; {len(missing)} never ran, {ignored} ignored with a reason")
    return 1 if missing else 0


sys.exit(main())
