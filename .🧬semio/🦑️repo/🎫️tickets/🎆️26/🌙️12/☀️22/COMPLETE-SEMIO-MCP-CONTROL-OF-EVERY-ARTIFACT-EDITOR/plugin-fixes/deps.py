"""🔎️ Names the crates a library's sources use that its manifest does not declare: python3 deps.py <tree> <Cargo.toml>…"""
import pathlib, re, sys

root = pathlib.Path(sys.argv[1]).resolve()

def without_tests(text):
    """Drops every `#[cfg(test)]` / `#[test]` item: a braced block by matching braces, else up to its semicolon."""
    out, at = [], 0
    for found in re.finditer(r'#\[(cfg\((?:all\(|any\()?test[^\]]*|test|cfg_attr\(test[^\]]*)\]', text):
        if found.start() < at:
            continue
        brace, semicolon = text.find("{", found.end()), text.find(";", found.end())
        if brace < 0 or 0 <= semicolon < brace:
            end = semicolon + 1 if semicolon >= 0 else len(text)
        else:
            depth, end = 0, brace
            while end < len(text):
                depth += {"{": 1, "}": -1}.get(text[end], 0)
                end += 1
                if depth == 0:
                    break
        out.append(text[at:found.start()])
        at = end
    out.append(text[at:])
    return "".join(out)

def sources(library):
    seen, queue = set(), [library]
    while queue:
        path = queue.pop().resolve()
        if path in seen or not path.exists():
            continue
        seen.add(path)
        text = path.read_text(errors="replace")
        text = without_tests(text)
        for found in re.finditer(r'#\[path\s*=\s*"([^"]+\.rs)"\]|include!\("([^"]+\.rs)"\)', text):
            queue.append(path.parent / (found[1] or found[2]))
        yield path, text

for manifest in sys.argv[2:]:
    manifest = pathlib.Path(manifest).resolve()
    toml = manifest.read_text()
    if not re.search(r'^name = "', toml, re.M):
        continue
    library = re.search(r'\[lib\][^\[]*?path\s*=\s*"([^"]+)"', toml, re.S)
    library = manifest.parent / (library[1] if library else "🦀️.rs")
    section, declared = "", set()
    for line in toml.splitlines():
        if line.startswith("["):
            section = line.strip("[]")
            tail = re.match(r"(?:target\..*\.)?dependencies\.(.+)", section)
            if tail:
                declared.add(tail[1].replace("-", "_").strip('"'))
        elif section.endswith("dependencies") and not section.endswith("dev-dependencies"):
            key = re.match(r'([A-Za-z0-9_-]+)\s*=(.*)', line)
            if key:
                declared.add(key[1].replace("-", "_"))
    own = re.search(r'^name = "([^"]+)"', toml, re.M)[1].replace("-", "_")
    used = {}
    for path, text in sources(library):
        code = re.sub(r"//[^\n]*|\"(?:[^\"\\]|\\.)*\"", "", text)
        aliases = set(re.findall(r"extern crate \w+ as (\w+)", code))
        for name in re.findall(r"(?<![\w:])(semio_[a-z0-9_]+)\s*(?:::|;| as )", code):
            if name not in declared and name != own and name not in aliases:
                used.setdefault(name, path)
    print(manifest.relative_to(root).parts[2:4], own, "files", len(list(sources(library))), "missing:", {name: path.name and str(path.relative_to(root))[-80:] for name, path in used.items()} or "none")
