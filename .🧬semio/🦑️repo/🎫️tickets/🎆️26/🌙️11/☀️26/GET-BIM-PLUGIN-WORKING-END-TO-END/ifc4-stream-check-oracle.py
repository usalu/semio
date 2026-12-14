from pathlib import Path
import json, ifcopenshell
cases=json.loads(Path(__file__).with_name("ifc4-stream-check.json").read_text())
for case in cases:
    schema=any("IFC4" in group for group in case["schema"])
    unique=len(case["ids"])==len(set(case["ids"]))
    ordered=all(a<b for a,b in zip(case["ids"],case["ids"][1:]))
    assert (schema and unique)==case["warm"]
    assert ("schema" if not schema else "ready" if ordered else "ordinary")==case["stream"]
    if case["name"] in ("monotonic","unsorted"):
        body="".join(f"#{i}=IFCCARTESIANPOINT((1.,2.));" for i in case["ids"])
        text="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC4'));ENDSEC;DATA;"+body+"ENDSEC;END-ISO-10303-21;"
        model=ifcopenshell.file.from_string(text)
        assert all(list(model.by_id(i).Coordinates)==[1.,2.] for i in case["ids"])
print("five IFC4 preflight vectors pass; both monotonic and unsorted IFC4 files decode")
