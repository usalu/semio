"""🧩️ Lists the Rust modules and relative TypeScript imports of recently changed files whose target file does not exist, so a build starts only from a complete replica. `unpublished` names targets no machine has published, which no component build reads: they are listed and do not hold a build back."""
import os, re, sys, time

root, hours = sys.argv[1], float(sys.argv[2])
since = time.time() - hours * 3600
skip = {"node_modules", ".git", ".cache", "target", "🗑️generated", "🧪️tests"}
endings = ("", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".json", "/index.ts", "/index.tsx")


def resolves(directory, target):
    stem = re.sub(r"\.(m?)js$", r".\1ts", target)
    return any(os.path.exists(os.path.join(directory, one + ending)) for one in (target, stem) for ending in endings)

rust = re.compile(r'''
    (?P<comment>//[^\n]*|/\*.*?\*/) |
    (?P<path>\#\[\s*path\s*=\s*"(?P<value>[^"]*)"\s*\]) |
    (?P<test>\#\[\s*cfg\s*\(\s*test\s*\)\s*\]) |
    (?P<text>b?r(?P<hashes>\#*)".*?"(?P=hashes) | b?"(?:\\.|[^"\\])*" | b?'(?:\\.[^']*|[^'\\])') |
    (?P<module>\bmod\s+(?P<name>\w+)\s*(?P<end>[;{])) |
    (?P<open>\{) | (?P<close>\}) | (?P<stop>;)
''', re.S | re.X)


def declared(text):
    """🦀️ The files that `#[path] mod x;` declarations name, relative to the declaring file's directory as rustc resolves them: inside inline modules below the directory their `#[path]` attributes or names make. Declarations under `#[cfg(test)]` are left out."""
    stack, attribute, test = [], None, False
    for token in rust.finditer(text):
        kind = token.lastgroup
        if kind == "path":
            attribute = token["value"]
        elif kind == "test":
            test = True
        elif kind == "module":
            if token["end"] == "{":
                stack.append((attribute if attribute is not None else token["name"], test))
            elif attribute is not None and not test and not any(hidden for _, hidden in stack):
                yield "/".join([part for part, _ in stack if part not in (None, ".")] + [attribute])
            attribute, test = None, False
        elif kind == "open":
            stack.append((None, test))
            attribute, test = None, False
        elif kind == "close":
            if stack:
                stack.pop()
        elif kind == "stop":
            attribute, test = None, False


script = re.compile(r'^(?:import|export)\b[^;"\'`]*?\bfrom\s*["\'](\.{1,2}/[^"\']+)["\']|^import\s*["\'](\.{1,2}/[^"\']+)["\']', re.M)
unpublished = ("🪪️hub-actor/🟦️.ts", "📄️paged-result/🦀️.rs")
missing = []
for top in ("🧰️framework", "✏️s", "🌎️hub"):
    for directory, names, files in os.walk(os.path.join(root, top)):
        names[:] = [name for name in names if name not in skip]
        for name in files:
            if not name.endswith((".rs", ".ts", ".tsx")) or ".test." in name:
                continue
            path = os.path.join(directory, name)
            try:
                if os.stat(path).st_mtime < since:
                    continue
                text = open(path, encoding="utf8").read()
            except OSError:
                continue
            targets = list(declared(text)) if name.endswith(".rs") else [a or b for a, b in script.findall(text)]
            for target in targets:
                if "$" not in target and "🤖️generated" not in target and "🧪️tests" not in target and "?" not in target and not resolves(directory, target):
                    missing.append(f"{os.path.relpath(path, root)} -> {target}")
print("\n".join(missing))
sys.exit(1 if any(not row.endswith(unpublished) for row in missing) else 0)
