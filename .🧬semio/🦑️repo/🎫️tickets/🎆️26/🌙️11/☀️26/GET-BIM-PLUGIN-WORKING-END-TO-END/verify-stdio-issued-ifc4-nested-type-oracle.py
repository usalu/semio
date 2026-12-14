from collections import Counter
from hashlib import sha256
import json
from pathlib import Path

import ifcopenshell

def scan(value, depth=0, in_list=False, in_typed=False):
    if isinstance(value, tuple):
        for item in value:
            yield from scan(item, depth + 1, True, in_typed)
    elif isinstance(value, ifcopenshell.entity_instance) and value.id() == 0:
        yield value.is_a(), depth, in_list, in_typed
        for item in value:
            yield from scan(item, depth + 1, in_list, True)

root = Path(__file__).parent
manifest = json.loads((root / "ground-bay-history.vectors.json").read_text())
for capture in manifest["captures"]:
    path = root / capture["path"]
    assert sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    source = ifcopenshell.open(str(path))
    typed = Counter()
    nested_examples = []
    for row in source:
        for index, value in enumerate(row):
            for name, depth, in_list, in_typed in scan(value):
                typed[name, depth, in_list, in_typed] += 1
                if depth and len(nested_examples) < 8:
                    nested_examples.append([row.id(), row.is_a(), index, name, depth, in_list, in_typed])
    assert typed[("IfcMassDensityMeasure", 0, False, False)] == 13
    report = {"capture": capture["path"], "typed": sum(typed.values()), "nested": sum(n for (_, d, _, _), n in typed.items() if d), "nestedExamples": nested_examples}
    print(json.dumps(report))
