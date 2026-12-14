"""🎨 Paint order of two plants set by hand, nothing else touched (only the `z` numbers of the named shapes are rewritten in the text): order.py <slug> <source asset json> <target asset json>.
Common ash, plan of 1:500 and 1:200 (`WOOD_FIRST`; 1:100 draws leaf strokes between the outlines and keeps its order): every wood outline is painted before every crown outline, each group in its old order, because the limbs and twigs lie under the crown masses (hidden.py measures it) and a paint order by bone showed them on top of the crown of another limb.
Stone pine, elevation and front of 1:500: the needle plates take the paint order they have at 1:200 (`PLATES`), far plates behind the near limbs and near plates in front of every limb, instead of all plates behind all wood."""
import json
import sys

from apply import span

WOOD_FIRST = {"common-ash": ("500", "200")}
PLATES = {
    "stone-pine": {
        "elevation": {"spray-pl-e1-needles-sun": 2.5, "spray-trunk-3-needles-shade": 2.51, "spray-pl-w2-needles-sun": 2.52, "spray-pl-w3-needles-shade": 2.53, "spray-pl-top-needles-sun": 4.34, "spray-pl-e3-needles-shade": 4.35, "spray-pl-w1-needles-sun": 4.36, "spray-pl-e2-needles-sun": 4.38},
        "front": {"mvb-pl-w3": 2.5009, "spray-pl-w3-needles-shade-mvs": 2.501, "mvb-pl-w1": 2.5109, "spray-pl-w1-needles-sun-mvs": 2.511, "mvb-pl-w2": 2.5199, "spray-pl-w2-needles-sun-mvs": 2.52, "mvb-pl-top": 4.3299, "spray-pl-top-needles-sun-mvs": 4.33, "spray-trunk-3-needles-shade": 4.35, "mvb-pl-e2": 4.3599, "spray-pl-e2-needles-sun-mvs": 4.36, "mvb-pl-e3": 4.3699, "spray-pl-e3-needles-shade-mvs": 4.37, "mvb-pl-e1": 4.3799, "spray-pl-e1-needles-sun-mvs": 4.38},
    }
}


def main(slug, source, target):
    text = open(source, encoding="utf-8").read()
    asset = json.loads(text)["asset"]
    edits = {}
    for scale in WOOD_FIRST.get(slug, ()):
        shapes = asset["representations"][scale]["geometry"]["plan"]
        old = sorted(range(len(shapes)), key=lambda i: (shapes[i]["z"], i))
        assert all(shapes[i]["id"].startswith(("wood-", "crown-")) for i in old), scale
        new = [i for i in old if shapes[i]["id"].startswith("wood-")] + [i for i in old if shapes[i]["id"].startswith("crown-")]
        for i, z in zip(new, [shapes[i]["z"] for i in old]):
            if shapes[i]["z"] != z:
                edits[("representations", scale, "geometry", "plan", i, "z")] = z
    for view, order in PLATES.get(slug, {}).items():
        shapes = asset["representations"]["500"]["geometry"][view]
        named = {s["id"]: i for i, s in enumerate(shapes)}
        assert set(order) <= set(named) and not [s["id"] for s in shapes if s["id"].startswith(("spray-", "mvb-")) and s["id"] not in order], view
        for name, z in order.items():
            edits[("representations", "500", "geometry", view, named[name], "z")] = z
    spans = sorted(((*span(text, 0, ["asset", *path]), z) for path, z in edits.items()), reverse=True)
    for a, b, z in spans:
        text = text[:a] + json.dumps(z) + text[b:]
    check = json.loads(text)["asset"]
    for path, z in edits.items():
        value = check
        for key in path:
            value = value[key]
        assert value == z
    open(target, "w", encoding="utf-8").write(text)
    print(f"{slug}: {len(edits)} paint orders written")


if __name__ == "__main__":
    main(*sys.argv[1:])
