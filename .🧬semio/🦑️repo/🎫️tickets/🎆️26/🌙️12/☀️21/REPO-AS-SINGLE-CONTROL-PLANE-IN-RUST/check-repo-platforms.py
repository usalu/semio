"""🔎️ Which platform-bound code of the `repo` binary is active where it cannot compile, read from the sources; nothing is compiled.

usage: SEMIO_ROOT=<checkout> python3 -I check-repo-platforms.py <metadata-<target>.json>...
`check-repo-targets.py --scan` writes the metadata files and runs this. SEMIO_SYMBOLS=1 also lists the declared C symbols.
"cfg-gap?" is a heuristic over unqualified calls; rows that the macOS target shows as well are not platform gaps.
"""
import json, os, re, sys

TARGETS = {
    "x86_64-unknown-linux-gnu": {"unix": True, "target_os": "linux", "target_env": "gnu", "target_arch": "x86_64", "target_family": "unix"},
    "aarch64-unknown-linux-musl": {"unix": True, "target_os": "linux", "target_env": "musl", "target_arch": "aarch64", "target_family": "unix"},
    "x86_64-pc-windows-gnu": {"windows": True, "target_os": "windows", "target_env": "gnu", "target_arch": "x86_64", "target_family": "windows"},
    "aarch64-apple-darwin": {"unix": True, "target_os": "macos", "target_env": "", "target_arch": "aarch64", "target_family": "unix"},
}
COMMON = {"target_pointer_width": "64", "target_endian": "little", "panic": "unwind"}

def blank(text):
    """Comments and string contents replaced by spaces, so that positions stay."""
    pattern = re.compile(r'//[^\n]*|/\*.*?\*/|b?r(#*)".*?"\1|b?"(?:\\.|[^"\\])*"|b?\'(?:\\.[^\']*|[^\\\'\n])\'', re.S)
    def empty(match):
        found = match.group(0)
        if found.startswith("/"):
            return re.sub(r"[^\n]", " ", found)
        return found[0] + re.sub(r"[^\n]", " ", found[1:-1]) + found[-1]
    return pattern.sub(empty, text)

def holds(expression, facts, features):
    tokens = re.findall(r'[A-Za-z_]+|"[^"]*"|[(),=]', expression)
    def read(at):
        name = tokens[at]
        if name in ("all", "any", "not") and at + 1 < len(tokens) and tokens[at + 1] == "(":
            values, at = [], at + 2
            while tokens[at] != ")":
                value, at = read(at)
                values.append(value)
                if tokens[at] == ",":
                    at += 1
            return (all(values) if name == "all" else any(values) if name == "any" else not values[0]), at + 1
        if at + 1 < len(tokens) and tokens[at + 1] == "=":
            wanted = tokens[at + 2].strip('"')
            have = wanted in features if name == "feature" else {**COMMON, **facts}.get(name) == wanted
            return have, at + 3
        return bool(facts.get(name, False)), at + 1
    return read(0)[0]

def span(code, at):
    """The end of the item, statement or arm that starts at `at`."""
    depth, first = 0, at
    while at < len(code):
        c = code[at]
        if c in "([":
            depth += 1
        elif c in ")]":
            depth -= 1
            if depth < 0:
                return at
        elif c == "{":
            braces = 1
            at += 1
            while at < len(code) and braces:
                braces += {"{": 1, "}": -1}.get(code[at], 0)
                at += 1
            if depth == 0:
                rest = re.match(r"\s*(else\b|[;,])", code[at:])
                if not rest:
                    return at
                if rest.group(1) != "else":
                    return at + rest.end()
                at += rest.end()
            continue
        elif c == "}":
            return at
        elif depth == 0 and c in ";,":
            if c == ";" or not re.search(r"\b(fn|impl|struct|enum|trait|where)\b", code[first:at]):
                return at + 1
        at += 1
    return at

def attributes(code, at):
    """End of the attribute that opens at `at`."""
    depth = 0
    for end in range(code.index("[", at), len(code)):
        depth += {"[": 1, "]": -1}.get(code[end], 0)
        if not depth:
            return end + 1
    return len(code)

def active_text(path, facts, features, cache):
    """The code of a file with everything configured out blanked, and the text of the same length."""
    if path not in cache:
        text = open(path, encoding="utf-8").read()
        cache[path] = (text, blank(text))
    text, code = cache[path]
    removed = []
    for match in re.finditer(r"#(!?)\[\s*cfg\s*\(", code):
        end = attributes(code, match.start())
        inner = text[match.end():text.rfind(")", match.end(), end)]
        if not holds(inner, {**facts, "test": False}, features):
            if match.group(1):
                return text, " " * len(code)
            start = end
            while True:
                more = re.match(r"\s*#\[", code[start:])
                if not more:
                    break
                start = attributes(code, start + more.end() - 2)
            removed.append((match.start(), span(code, start)))
    out = list(code)
    for a, b in removed:
        for i in range(a, b):
            if out[i] != "\n":
                out[i] = " "
    return text, "".join(out)

def modules(root, facts, features, cache):
    seen, stack = {}, [(root, True)]
    missing = []
    while stack:
        path, is_root = stack.pop()
        if path in seen:
            continue
        text, code = active_text(path, facts, features, cache)
        seen[path] = (text, code)
        directory = os.path.dirname(path)
        stem = os.path.splitext(os.path.basename(path))[0]
        base = directory if is_root or stem in ("mod", "lib", "main") else os.path.join(directory, stem)
        for match in re.finditer(r"((?:#\[[^\n]*?\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?\bmod\s+([A-Za-z_0-9]+)\s*;", code):
            raw = text[match.start():match.end()]
            explicit = None
            last = [found for found in re.finditer(r'#\[\s*path\s*=\s*"([^"]+)"', raw)]
            path_attribute = last[-1] if last else None
            if not path_attribute:
                for found in re.finditer(r'#\[\s*cfg_attr\s*\((.*?),\s*path\s*=\s*"([^"]+)"\s*\)\s*\]', raw):
                    if holds(found.group(1), facts, features):
                        explicit = found.group(2)
            else:
                explicit = path_attribute.group(1)
            name = match.group(2)
            candidates = [os.path.join(directory, explicit)] if explicit else [os.path.join(base, name + ".rs"), os.path.join(base, name, "mod.rs")]
            for candidate in candidates:
                if os.path.isfile(candidate):
                    stack.append((os.path.normpath(candidate), bool(explicit) or candidate.endswith("mod.rs")))
                    break
            else:
                missing.append((path, name))
    return seen, missing

UNIX_ONLY = r"std::os::(?:unix|fd)\b|\bos::unix::|libc::(?:kill|fork|setsid|setpgid|getuid|geteuid|flock|fcntl|ioctl|poll|sigaction|signal|SIG(?:KILL|HUP|USR\d|TERM|PIPE|STOP|CONT|QUIT)|O_(?:NOFOLLOW|DIRECTORY|CLOEXEC|NONBLOCK)|statvfs|statfs|mmap|getrlimit|setrlimit|waitpid|openat|getpgrp|getpgid|sysconf|getloadavg|geteuid|isatty|tcgetattr|winsize)\b"
WINDOWS_ONLY = r"std::os::windows\b|\bos::windows::"
MACOS_ONLY = r"std::os::macos\b|os::darwin|\b(?:getattrlistbulk|clonefile|clonefileat|fclonefileat|renamex_np|renameatx_np|proc_pidinfo|proc_pidpath|proc_listpids|sysctlbyname|host_statistics64|mach_task_self|mach_host_self|FSEventStreamCreate|kqueue|kevent)\b|libc::(?:F_FULLFSYNC|O_EVTONLY|O_SYMLINK|SO_NOSIGPIPE|__error|kinfo_proc|getmntinfo|MNT_NOWAIT|RENAME_SWAP)\b"
LINUX_ONLY = r"std::os::linux\b|\b(?:inotify_init1|epoll_create1|prctl|renameat2|memfd_create|statx)\b|libc::(?:__errno_location|O_PATH|O_TMPFILE|FICLONE|SYS_[a-z_0-9]+)\b"

def check(metadata):
    target = os.path.basename(metadata).split("metadata-")[-1].removesuffix(".json")
    facts = TARGETS[target]
    data = json.load(open(metadata))
    nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
    packages = {package["id"]: package for package in data["packages"]}
    start = next(i for i, p in packages.items() if p["name"] == "semio-framework-repo-cli")
    todo, wanted = [start], set()
    while todo:
        current = todo.pop()
        if current in wanted:
            continue
        wanted.add(current)
        for dependency in nodes[current]["deps"]:
            if any(kind["kind"] != "dev" for kind in dependency["dep_kinds"]):
                todo.append(dependency["pkg"])
    findings, cache, files, missing, externals = [], {}, 0, 0, []
    gaps, symbols = [], {}
    for identity in sorted(wanted):
        package = packages[identity]
        if package["source"] is not None:
            continue
        features = set(nodes[identity]["features"])
        for unit in package["targets"]:
            if not ("lib" in unit["kind"] or "rlib" in unit["kind"] or "proc-macro" in unit["kind"] or unit["name"] == "repo" and "bin" in unit["kind"]):
                continue
            seen, lost = modules(unit["src_path"], facts, features, cache)
            missing += len(lost)
            declaration = re.compile(r"\b(?:fn|struct|enum|const|static|type|trait|mod)\s+([A-Za-z_][A-Za-z_0-9]*)")
            defined = {name for _, code in seen.values() for name in declaration.findall(code)}
            imported = {name for _, code in seen.values() for use in re.findall(r"\buse\s+[^;]+;", code) for name in re.findall(r"[A-Za-z_][A-Za-z_0-9]*", use)}
            everywhere = {name for path in seen for name in declaration.findall(cache[path][1])}
            for path, (text, code) in seen.items():
                for match in re.finditer(r"(?<![\.\w])(?<!fn )([a-zA-Z_][A-Za-z_0-9]*)\s*(?=\(|::<)", code):
                    name = match.group(1)
                    if name in everywhere and name not in defined and name not in imported:
                        gaps.append((package["name"], path, code.count("\n", 0, match.start()) + 1, name))
                for match in re.finditer(r"\blibc::([A-Za-z_0-9]+)", code):
                    symbols.setdefault("libc::" + match.group(1), path)
                for block in re.finditer(r'extern\s+"[^"]*"\s*\{', code):
                    body = code[block.end():span(code, block.end() - 1)]
                    library = re.findall(r'#\[\s*link\s*\(\s*name\s*=\s*"([^"]+)"', text[max(0, block.start() - 200):block.start()])
                    for name in re.findall(r"\bfn\s+([A-Za-z_0-9]+)", body):
                        symbols.setdefault("extern " + name + (" @" + library[-1] if library else ""), path)
            files += len(seen)
            for path, (text, code) in seen.items():
                patterns = []
                if not facts.get("unix"):
                    patterns.append(("unix-only", UNIX_ONLY))
                if not facts.get("windows"):
                    patterns.append(("windows-only", WINDOWS_ONLY))
                if facts["target_os"] != "macos":
                    patterns.append(("macos-only", MACOS_ONLY))
                if facts["target_os"] != "linux":
                    patterns.append(("linux-only", LINUX_ONLY))
                for kind, pattern in patterns:
                    for match in re.finditer(pattern, code):
                        findings.append((kind, package["name"], path, code.count("\n", 0, match.start()) + 1, match.group(0)))
    return target, len(wanted), files, missing, findings, gaps, symbols

root = os.environ.get("SEMIO_ROOT", "")
for metadata in sys.argv[1:]:
    target, crates, files, missing, findings, gaps, symbols = check(metadata)
    print(f"== {target}: {crates} crates, {files} source files, {missing} unresolved modules, {len(findings)} findings")
    last = None
    for kind, package, path, line, found in sorted(findings, key=lambda row: (row[0], row[2], row[3])):
        if (kind, path) != last:
            last = (kind, path)
            same = [row for row in findings if row[0] == kind and row[2] == path]
            print(f"  {kind} {os.path.relpath(path, root or '/')}:{line} {found} (x{len(same)})")
    for package, path, line, name in sorted(set(gaps), key=lambda row: (row[1], row[2])):
        print(f"  cfg-gap? {os.path.relpath(path, root or '/')}:{line} {name}")
    if os.environ.get("SEMIO_SYMBOLS"):
        for name, path in sorted(symbols.items()):
            print(f"  symbol {name}  {os.path.relpath(path, root or '/')[-90:]}")
