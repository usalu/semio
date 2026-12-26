"""🧪️ Lists the crates with tests of the named plugins of a tree and where a worker can run them: python3 fleet-unit-tests.py <tree> <known tree> <plugin …>. For each crate the reachable tests, the workspaces whose lock names it (root, hub, its own), development dependencies, with any of which Cargo refuses to test a crate that is no member there, and external packages the locks of the known tree do not name. Writes <ticket>/🗑️generated/fleet/unit-tests.json."""
import json, os, re, sys

T = os.path.dirname(os.path.abspath(__file__))
TREE, KNOWN, PLUGINS = sys.argv[1].rstrip("/"), sys.argv[2].rstrip("/"), sys.argv[3:]
PLAIN = lambda text: re.sub(r"\\u[0-9a-fA-F]{4}|\\U[0-9a-fA-F]{8}", lambda hit: chr(int(hit[0][2:], 16)), text)
read = lambda path: open(path, encoding="utf8", errors="replace").read()


def lock(path):
    crates = {}
    for block in read(path).split("[[package]]")[1:]:
        needs = re.search(r"\ndependencies = \[(.*?)\]", block, re.S)
        crates.setdefault(re.search(r'name = "(.*?)"', block)[1], []).append((re.search(r'version = "(.*?)"', block)[1], 'source = "' in block, [entry.split()[:2] for entry in re.findall(r'"(.*?)"', needs[1])] if needs else []))
    return crates


def outside(crates, name):
    seen, open_, found = set(), [(name, entry) for entry in crates.get(name, [])], set()
    while open_:
        crate, (version, foreign, needs) = open_.pop()
        if (crate, version) in seen:
            continue
        seen.add((crate, version))
        if foreign:
            found.add((crate, version))
        for need in needs:
            entries = crates.get(need[0], [])
            open_ += [(need[0], entry) for entry in entries if len(need) < 2 or entry[0] == need[1]] or [(need[0], entry) for entry in entries]
    return found


def tests(folder, manifest):
    library = re.search(r"\[lib\](.*?)(\n\[|\Z)", manifest, re.S)
    path = library and re.search(r'path = "(.*?)"', library[1])
    open_, seen, count = [os.path.normpath(os.path.join(folder, PLAIN(path[1]) if path else "src/lib.rs"))], set(), 0
    open_ += [os.path.normpath(os.path.join(folder, PLAIN(entry))) for entry in re.findall(r'\[\[test\]\][^\[]*?path = "(.*?)"', manifest)]
    while open_:
        file = open_.pop()
        if file in seen or not os.path.isfile(file):
            continue
        seen.add(file)
        text, near = read(file), os.path.dirname(file)
        count += len(re.findall(r"#\[(?:[a-z_]+::)*(?:async_)?test\b", text))
        open_ += [os.path.normpath(os.path.join(near, PLAIN(entry))) for entry in re.findall(r'#\[path\s*=\s*"(.*?)"\]', text) + re.findall(r'include!\(\s*"(.*?)"', text)]
        for name in re.findall(r"(?m)^\s*(?:pub(?:\([a-z]+\))? )?mod ([a-z_0-9]+);", text):
            open_ += [f"{near}/{name}.rs", f"{near}/{name}/mod.rs"]
    return count


section = lambda manifest, head: re.search(r"(?m)^\[" + head + r"\](.*?)(?=^\[|\Z)", manifest, re.S | re.M)
known = {(name, entry[0]) for path in ("Cargo.lock", "🌎️hub/Cargo.lock") for name, entries in lock(f"{KNOWN}/{path}").items() for entry in entries if entry[1]}
shared = {"root": lock(f"{TREE}/Cargo.lock"), "hub": lock(f"{TREE}/🌎️hub/Cargo.lock")}
rows, own = [], {}
for plugin in PLUGINS:
    home = next(entry for entry in os.listdir(f"{TREE}/✏️s/🔌️plugins") if entry.endswith(plugin))
    for folder, folders, names in os.walk(f"{TREE}/✏️s/🔌️plugins/{home}"):
        folders[:] = [name for name in folders if name not in ("target", "node_modules", ".cache")]
        if "Cargo.toml" not in names:
            continue
        manifest = read(folder + "/Cargo.toml")
        name = re.search(r'(?m)^name = "(.*?)"', manifest)
        count = tests(folder, manifest) if name else 0
        if not count:
            continue
        wanted, extra = section(manifest, "dev-dependencies"), []
        normal = set(re.findall(r'(?m)^"?([A-Za-z0-9_-]+)"?(?:\.workspace)?\s*=', (section(manifest, "dependencies") or ["", ""])[1]))
        if wanted:
            extra = sorted(set(re.findall(r'(?m)^"?([A-Za-z0-9_-]+)"?(?:\.workspace)?\s*=', wanted[1])) - normal)
        extra += re.findall(r"(?m)^\[dev-dependencies\.(.*?)\]", manifest)
        if (wanted and wanted[1].strip()) or extra or re.search(r"(?m)^\[target\..*dev-dependencies", manifest):
            extra = extra or ["named twice"]
        up = folder
        while len(up) > len(TREE) and not (os.path.isfile(up + "/Cargo.toml") and re.search(r"(?m)^\[workspace", read(up + "/Cargo.toml"))):
            up = os.path.dirname(up)
        if up not in own:
            own[up] = lock(up + "/Cargo.lock") if os.path.isfile(up + "/Cargo.lock") else {}
        places = [place for place, crates in shared.items() if name[1] in crates and (not extra or os.path.realpath(up) == os.path.realpath(f"{TREE}/🌎️hub" if place == "hub" else TREE))]
        extra = [] if places else extra
        news = sorted(outside(own[up], name[1]) - known) if name[1] in own[up] else None
        rows.append({"plugin": plugin, "crate": name[1], "tests": count, "shared": places, "dev": extra, "own": os.path.relpath(up, TREE), "news": news and [" ".join(entry) for entry in news]})
json.dump(rows, open(f"{T}/🗑️generated/fleet/unit-tests.json", "w"), ensure_ascii=False, indent=1)
for plugin in PLUGINS:
    mine = [row for row in rows if row["plugin"] == plugin]
    easy = [row for row in mine if row["shared"] and not row["dev"]]
    alone = [row for row in mine if row not in easy and row["news"] == [] or row not in easy and row["news"] is None and False]
    rest = [row for row in mine if row not in easy and row not in alone]
    print(f"{plugin}: {len(mine)} crates, {sum(row['tests'] for row in mine)} tests | hub/root {len(easy)} ({sum(row['tests'] for row in easy)}) | own workspace, nothing unknown {len(alone)} ({sum(row['tests'] for row in alone)}) | unknown packages or no lock {len(rest)} ({sum(row['tests'] for row in rest)})")
