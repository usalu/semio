"""🎨 Paint order of the common ash plan at 1:100 set by hand, as the fable-trees lane set it at 1:200 and 1:500: order.py <source asset json> <target asset json>.
Every wood outline is painted before every crown outline and leaf stroke, each group in its old order (the leaf strokes stay right after the crown outline they lie on), because limbs and twigs lie under the crown masses and the order by limb showed them on top of the crown of another limb. Only `z` numbers are rewritten in the text."""
import json
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "🧰️fable-trees"))
from apply import span


def main(source, target):
    text = open(source, encoding="utf-8").read()
    shapes = json.loads(text)["asset"]["representations"]["100"]["geometry"]["plan"]
    old = sorted(range(len(shapes)), key=lambda i: (shapes[i]["z"], i))
    assert all(shapes[i]["id"].startswith(("wood-", "crown-", "leaf-")) for i in old)
    new = [i for i in old if shapes[i]["id"].startswith("wood-")] + [i for i in old if not shapes[i]["id"].startswith("wood-")]
    edits = {i: z for i, z in zip(new, [shapes[i]["z"] for i in old]) if shapes[i]["z"] != z}
    for a, b, z in sorted(((*span(text, 0, ["asset", "representations", "100", "geometry", "plan", i, "z"]), z) for i, z in edits.items()), reverse=True):
        text = text[:a] + json.dumps(z) + text[b:]
    check = json.loads(text)["asset"]["representations"]["100"]["geometry"]["plan"]
    assert all(check[i]["z"] == z for i, z in edits.items())
    order = sorted(range(len(check)), key=lambda i: (check[i]["z"], i))
    assert [check[i]["id"].startswith("wood-") for i in order] == sorted((check[i]["id"].startswith("wood-") for i in order), reverse=True)
    open(target, "w", encoding="utf-8").write(text)
    print(f"common-ash: {len(edits)} paint orders written")


if __name__ == "__main__":
    main(*sys.argv[1:])
