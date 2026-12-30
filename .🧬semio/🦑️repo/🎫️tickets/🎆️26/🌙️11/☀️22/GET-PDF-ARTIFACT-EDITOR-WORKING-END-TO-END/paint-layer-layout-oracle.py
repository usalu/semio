import json, itertools
from pathlib import Path
rows=json.loads(Path(__file__).with_name("paint-layer-layout-cases.json").read_text())["cases"]
for row in rows:
    objects=row["objects"]; ends=list(itertools.accumulate(map(len,objects))); starts=[0]+ends[:-1] if ends else []
    ranges=list(map(list,zip(starts,ends)))
    flat=list(itertools.chain.from_iterable(objects))
    assert ranges==row["ranges"] and [x["id"] for x in flat]==row["flat"],row["name"]
    assert [flat[a:b] for a,b in ranges]==objects
    for cursor in range(len(flat)+1):
        assert flat[:cursor]+flat[cursor:]==flat
print(f"{len(rows)} layer-order cases passed")
