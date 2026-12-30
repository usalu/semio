"""🕸️ Which of the files the hub lacks are imported, mounted or listed by a live source file."""
import collections, json, os, pathlib, re, subprocess, sys
import land

LIVE = land.REPO
missing = set(json.load(open("🗑️generated/hubnew.json"))["missing"])
listing = subprocess.run(["git", "-c", "core.quotepath=off", "ls-files", "-co", "--exclude-standard", "-z", "--", "🧰️framework", "✏️s", "🌎️hub", "Cargo.toml", "📋️build-owners.json"], cwd=LIVE, capture_output=True, check=True).stdout.decode().split("\0")
sources = [path for path in listing if path.endswith((".ts", ".tsx", ".mjs", ".rs", ".toml", ".json", ".py")) and "/.🧬semio" not in path and "🗑️generated" not in path]
quoted = re.compile(r"""["']((?:\.\.?/|[^"'\n]*/)[^"'\n]{1,400})["']""")
used = collections.defaultdict(set)
for path in sources:
    try:
        text = (LIVE / path).read_text(encoding="utf-8", errors="ignore")
    except OSError:
        continue
    if "/" not in text:
        continue
    folder = os.path.dirname(path)
    for value in quoted.findall(text):
        value = value.split("?")[0]
        options = [os.path.normpath(os.path.join(folder, value))]
        if path.endswith((".rs",)):
            options.append(os.path.normpath(os.path.join(folder, os.path.basename(path)[:-3], value)))
        if path.endswith("Cargo.toml"):
            options.append(os.path.normpath(os.path.join(folder, value, "Cargo.toml")))
        if path.endswith(".json"):
            options.append(os.path.normpath(value))
        for option in options:
            for candidate in (option, option + ".ts", option + ".tsx"):
                if candidate in missing and candidate != path:
                    used[candidate].add(path)
for path in missing:
    if path.endswith("Cargo.toml") or path.endswith("📋️project.json"):
        pass
rows = sorted((path, sorted(used.get(path, ()))) for path in missing)
needed = [(path, by) for path, by in rows if any(other not in missing for other in by)]
pathlib.Path("🗑️generated/needed.json").write_text(json.dumps(needed, ensure_ascii=False, indent=1), encoding="utf-8")
short = lambda p: p.replace("🧰️framework/🛍️products/💻️os/🔨️modules/", "OS/").replace("🧰️framework/", "FW/").replace("✏️s/🔌️plugins/", "S/")
text = "# New files of g1-m18 that the hub does not hold (28 December 01:25)\n\nAsked by the read route for 1413 files created here since 27 December 05:00: 111 are absent on `g1-server`, 7 differ. None was sent by any other route.\n\n## Imported, mounted or listed by a file that is not itself missing (" + str(len(needed)) + ")\n\n"
text += "".join(f"- `{path}`\n  - used by `{next(other for other in by if other not in missing)}`\n" for path, by in needed)
text += "\n## The other missing files\n\n" + "".join(f"- `{path}`\n" for path, by in rows if not any(other not in missing for other in by))
pathlib.Path("hub-missing-new-files.md").write_text(text, encoding="utf-8")
print(len(needed), "needed by live files;", len(missing) - len(needed), "others")
areas = collections.Counter(short(path).split("/")[0] + "/" + "/".join(short(path).split("/")[1:3]) for path, _ in needed)
for area, count in areas.most_common(14):
    print(f"  {count:3d} {area}")
