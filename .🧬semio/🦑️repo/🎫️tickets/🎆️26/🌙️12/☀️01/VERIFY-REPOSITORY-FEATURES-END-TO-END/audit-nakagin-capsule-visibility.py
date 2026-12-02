import hashlib
import importlib
from pathlib import Path
import sys
from time import perf_counter


root = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
sys.path.insert(0, str(root))
visuals = importlib.import_module("🎓️teaching.🏛️architecture.🏢️nakagin.🎨️visuals.🐍️")
slots = {}
for slot in visuals._model.slots():
    slots.setdefault((slot.type, slot.layout, slot.facade), slot)
    if len(slots) == 4:
        break

view = visuals.make_view("axon", (0, 0, 0), 1, (0, 0, 0))
assemblies = [
    visuals._assembly_items(
        visuals._slot_parts(slot, 1), base=visuals.CAPSULE, groups={}, plane=slot.plane, lod=True, glass_opacity=1
    )
    for slot in slots.values()
]

begin = perf_counter()
padding_values = tuple(map(float, sys.argv[1:])) or (0.0, 0.18)
for items in assemblies:
    visuals._OPAQUE_VISIBILITY.clear()
    indices = {id(item): index for index, item in enumerate(items)}
    for padding in padding_values:
        indices_kept = [indices[id(item)] for item in visuals._opaque_visible(items, view, padding)]
        digest = hashlib.sha256(bytes(str(indices_kept), "ascii")).hexdigest()
        print(f"{len(items)} input, {len(indices_kept)} retained, padding {padding:g}, {digest}", flush=True)
print(f"Visibility elapsed {perf_counter() - begin:.3f}s")
