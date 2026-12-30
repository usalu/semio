# Writes reload-proof-6x6x4.txt: a 144-slot wfc3d problem with more than one symbol page, from the tower example's tiles and rules.
import itertools, pathlib
ticket = pathlib.Path(__file__).resolve().parent
example = next(ticket.parents[6].glob("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🗼️tower-stack/🖼️assets/🗼️tower-stack/🗣️.dsl.semio"))
text = example.read_text(encoding="utf-8")
head = text[:text.index("slots [")].replace("seed=19", "seed=144")
tail = text[text.index("tiles ["):]
cells = [(x, y, z) for z, y, x in itertools.product(range(4), range(6), range(6))]
name = {cell: f"cell-{cell[0]}-{cell[1]}-{cell[2]}" for cell in cells}
slots = [f"  {name[c]} {2 * c[0]} {2 * c[1]} {3 * c[2]} 2 2 3 _ _" for c in cells]
edges = []
for axis, relation in ((0, "beside"), (1, "beside"), (2, "above")):
    for cell in cells:
        other = tuple(value + (1 if index == axis else 0) for index, value in enumerate(cell))
        if other in name:
            edges.append(f"  edge-{'xyz'[axis]}-{cell[0]}-{cell[1]}-{cell[2]} {name[cell]} {name[other]} {relation}")
body = (head + "slots [id:TEXT x:NUM y:NUM z:NUM width:NUM height:NUM depth:NUM pinned:TEXT restricted:LIST] {\n" + "\n".join(slots)
        + "\n}\nedges [id:TEXT from-slot-id:TEXT to-slot-id:TEXT relation:TEXT] {\n" + "\n".join(edges) + "\n}\n" + tail)
(ticket / "reload-proof-6x6x4.txt").write_text(body, encoding="utf-8")
print(len(slots), "slots", len(edges), "edges", len(body.encode()), "bytes")
