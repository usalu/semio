from pathlib import Path
import json, ifcopenshell
cases=json.loads(Path(__file__).with_name("ifc2x3-frontier.json").read_text())
for case in cases:
    ids=case["ids"]
    if not case["header"]: actual="invalid-header"
    elif 0 in ids: actual="invalid-instance"
    elif any(a>=b for a,b in zip(ids,ids[1:])): actual="ordinary"
    elif any(ref not in set(ids) for ref in case["references"]): actual="missing"
    else: actual="ready"
    assert actual==case["outcome"],case
for order in ([1,2],[2,1]):
    rows={1:"#1=IFCCARTESIANPOINT((1.,2.));",2:"#2=IFCPOLYLINE((#1,#1));"}
    text="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;"+"".join(rows[i] for i in order)+"ENDSEC;END-ISO-10303-21;"
    model=ifcopenshell.file.from_string(text)
    assert [point.id() for point in model.by_id(2).Points]==[1,1]
print("seven IFC2X3 partial-frontier vectors pass; ordered and unordered valid files decode")
