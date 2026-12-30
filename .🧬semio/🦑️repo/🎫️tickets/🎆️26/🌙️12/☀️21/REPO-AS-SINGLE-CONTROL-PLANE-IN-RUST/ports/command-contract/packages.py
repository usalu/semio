"""📦️ Splits the listed one-language places into seven packages of about equal size, one per turn owner 9–15.

Run with the tree the line numbers shall refer to: `python3 -I packages.py <root with turn 8 and top.json applied>`."""
import collections, pathlib, re, sys

here = pathlib.Path(__file__).resolve().parent
tree = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
live = pathlib.Path.cwd() / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
sys.path.insert(0, str(live / "⌨️cli/🚥️outcome/🧪️tests"))
oracle = __import__("🐍️")

OWNERS = [
    (9, "a751a5ae56419227a", "administrative commands", ("⌨️cli", "🚀️launcher", "🎫️tickets", "🏗️authoring", "🔬️typecheck", "🩺️", ".")),
    (10, "aadd8bbb753022323", "one catalogue, MCP", ("🔌️mcp", "💻️client", "🔗️graphql", "🧩️providers", "🪝️hooks")),
    (11, "a6e67790f0c130e19", "dashboard", ("🎛️dashboard", "📡️events", "🚧️blockers")),
    (12, "a6d49a041d2556a1f", "developer tools", ("🎛️commands", "🔍️discovery", "🧪️test", "⚖️laws", "🧩️units", "🦀️test-rust")),
    (13, "ad7ab4b1254445e3c", "broker, pool, storage", ("🖥️server", "🌡️host-capacity", "🛰️serve", "🌐️remote-execution", "🗓️scheduler", "🏡️resident", "🧱️job-limits")),
    (14, "ab80760a0d249442b", "caches and native builds", ("⚡️caching", "🏃️process", "🧹️cache-gc", "🎚️mode", "🕸️graph", "⌨️command")),
    (15, "a45311d2f8ca712a1", "shared tree, sources, snapshots", ("🤝️shared-worktree", "📥️source", "📸️snapshot", "🚉️land", "🚢️fleet-status", "🚧️limits", "🔒️leases")),
]

places = collections.defaultdict(list)
for found in oracle.scan(tree):
    kind, place = found.split(": ", 1)
    if kind != "language":
        continue
    path, line = place.rsplit(":", 1)
    folder = (live / path).parent
    while folder != live and not (folder / "📦️packages/🦀️rust/Cargo.toml").is_file():
        folder = folder.parent
    places[folder.relative_to(live).as_posix()].append((path, int(line), (tree / path).read_text(encoding="utf8").split("\n")[int(line) - 1].strip()[:200]))

total = sum(map(len, places.values()))
limit = total // len(OWNERS) + 8
load = {turn: 0 for turn, *_ in OWNERS}
chosen = {}
ordered = sorted(places, key=lambda crate: (-len(places[crate]), crate))
for crate in ordered:
    parts = crate.split("/")
    fitting = [turn for turn, _, _, areas in OWNERS if any(part in areas or any(part.startswith(area) for area in areas if area.endswith("️") and len(area) < 4) for part in reversed(parts))]
    open_to = [turn for turn in fitting if load[turn] + len(places[crate]) <= limit]
    if open_to:
        chosen[crate] = min(open_to, key=load.get)
        load[chosen[crate]] += len(places[crate])
for crate in ordered:
    if crate not in chosen:
        chosen[crate] = min(load, key=load.get)
        load[chosen[crate]] += len(places[crate])

if "--apply" not in sys.argv:
    print("checked, nothing written (--apply writes)")
    sys.exit(0)
folder = here / "packages"
folder.mkdir(exist_ok=True)
overview = "| Package | Owner | Area | Crates | Places |\n|---|---|---|---|---|\n"
for turn, agent, area, _ in OWNERS:
    crates = sorted((crate for crate in places if chosen[crate] == turn), key=lambda crate: (-len(places[crate]), crate))
    overview += f"| [P{turn}](packages/P{turn}.md) | {agent} | {area} | {len(crates)} | {load[turn]} |\n"
    text = f"# 📦️ Package P{turn} — {area} ({agent})\n\n{load[turn]} places in {len(crates)} crates. Guide: `../errors.md`. Finished examples: the Cargo receipts crate for typed faults\n(`../receipts.py`), the repo-cli verbs for sentences at a command edge (`../top.py`). No crate here is in another package.\n"
    for crate in crates:
        text += f"\n## `{crate}` ({len(places[crate])})\n\n" + "".join(f"- `{path}:{line}` `{source.replace(chr(96), chr(39))}`\n" for path, line, source in sorted(places[crate]))
    (folder / f"P{turn}.md").write_text(text, encoding="utf8")
(here / "packages.md").write_text(f"# 📦️ Who converts which crate\n\n{total} places left after turn 8 and `top.json`; line numbers refer to that state.\n\n{overview}", encoding="utf8")
print(total, load, len(places))
