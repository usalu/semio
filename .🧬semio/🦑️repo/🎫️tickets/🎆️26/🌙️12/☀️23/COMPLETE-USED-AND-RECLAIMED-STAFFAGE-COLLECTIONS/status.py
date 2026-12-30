"""📋️ Reads the live catalogue and prints how far the 75 rows of assign.json are, per asset, style and scale: `python3 status.py [--open]`; exit 1 while a cell is missing."""
import json, pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
CATALOG = HERE.parents[6] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
STYLES, SCALES = ("goofy", "aquarell", "manga", "futuristic", "retro"), ("50", "100", "200", "500")
manifest = json.loads((CATALOG / "🔣️.json").read_text())
entries = {entry["id"]: entry for entry in manifest["entries"]}
members = {row["id"]: set(row["assets"]) for row in manifest["collections"]}


def cells(document):
    return {s for s in SCALES if all(document.get(k, {}).get(s, {}).get("status", "authored" if document.get(k, {}).get(s) else "") == "authored" for k in ("representations", "volumes"))}


if __name__ == "__main__":
    done, total, lines = 0, 0, []
    for row in json.loads((HERE / "assign.json").read_text()):
        folder, gaps = CATALOG / row["folder"] / row["slug"], []
        file = folder / "🔣️.json"
        found = {"realistic": cells(json.loads(file.read_text())["asset"]) if file.exists() else set()}
        for style in STYLES:
            rendition = folder / "🎭️styles" / style / "🔣️.json"
            try:
                found[style] = cells(json.loads(rendition.read_text())["rendition"]) if rendition.exists() else set()
            except (json.JSONDecodeError, KeyError) as error:
                found[style] = set()
                gaps.append(f"{style} unreadable: {error}")
        entry = entries.get(row["slug"])
        if file.exists() and entry is None: gaps.append("no manifest row")
        if entry and row["slug"] not in members[row["collection"]]: gaps.append("not in collection")
        if entry: gaps += [f"{s} not registered" for s in STYLES if found[s] and s not in entry["styles"]]
        if entry and not (HERE / "reports" / f"{row['slug']}.md").exists(): gaps.append("no report")
        for style, scales in found.items():
            done, total = done + len(scales), total + 4
            if len(scales) < 4: gaps.append(f"{style} {len(scales)}/4")
        lines.append((row["row"], row["slug"], gaps, bool(found["realistic"])))
    for number, slug, gaps, published in lines:
        if gaps and (published or "--open" in sys.argv): print(f"{number:02d} {slug}: {', '.join(gaps)}")
    print(f"published {sum(p for *_, p in lines)}/75, complete {sum(not g for _, _, g, _ in lines)}/75, cells {done}/{total}, manifest {len(entries)}")
    sys.exit(done < total or any(g for _, _, g, _ in lines))
