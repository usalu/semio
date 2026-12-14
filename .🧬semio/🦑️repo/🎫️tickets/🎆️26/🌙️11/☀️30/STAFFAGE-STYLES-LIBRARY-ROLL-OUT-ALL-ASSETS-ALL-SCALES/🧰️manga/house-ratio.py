"""📉️ Prints, for house drafts under `🗑️generated/manga/house-draft` (or the catalog rendition with `--catalog`), the share of the 1:50 sheet that 1:100, 1:200 and 1:500 keep: solids and shapes per view, with `!` where the ceiling for houses (75 / 60 / 40 %) is passed. Run: `python3 house-ratio.py [--catalog] <slug> [<slug> ...]`."""
import glob, json, os, sys
HERE = os.path.dirname(os.path.abspath(sys.argv[0]))
CATALOG = "--catalog" in sys.argv
CEILING = {"100": 75, "200": 60, "500": 40}


def find(node, key):
    """🔎️ First value stored under `key` anywhere in a JSON tree."""
    if isinstance(node, dict):
        if key in node:
            return node[key]
        node = list(node.values())
    for child in node if isinstance(node, list) else []:
        found = find(child, key)
        if found is not None:
            return found
    return None


for slug in [a for a in sys.argv[1:] if not a.startswith("--")]:
    path = glob.glob(os.path.join(HERE, "../../../../../../../../*teaching/*architecture/*staffage/*catalog/*houses", slug, "*styles/manga/*.json"))[0] if CATALOG else os.path.join(HERE, "../🗑️generated/manga/house-draft", slug + ".json")
    sheet = json.load(open(path))
    shapes, solids = find(sheet, "representations"), find(sheet, "volumes")
    count = lambda scale: [len(solids[scale]["body"])] + [len(shapes[scale]["geometry"][view]) for view in ("elevation", "front", "plan")]
    base = count("50")
    print(slug, "1:50 solids/elevation/front/plan", base, "| " + " | ".join(f"1:{scale} " + " ".join(f"{round(100 * n / b)}{'!' if 100 * n / b > limit + 0.5 else ''}" for n, b in zip(count(scale), base)) for scale, limit in CEILING.items()))
