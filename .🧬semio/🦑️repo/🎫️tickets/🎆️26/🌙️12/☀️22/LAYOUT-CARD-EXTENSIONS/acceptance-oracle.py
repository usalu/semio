"""🔮️ Reads one exported Layout file with readers that share no code with the writers; prints one JSON verdict. Usage: python3 -I acceptance-oracle.py <kind> <file>"""
import json, sys, zipfile, re, xml.etree.ElementTree as ET

def idml(path):
    with zipfile.ZipFile(path) as z:
        assert z.testzip() is None, "corrupt zip member"
        names = z.namelist()
        assert names[0] == "mimetype" and z.read("mimetype").startswith(b"application/vnd.adobe.indesign-idml-package"), "mimetype entry"
        assert "designmap.xml" in names, "designmap.xml"
        for name in names:
            if name.endswith(".xml"):
                ET.fromstring(z.read(name))
        spreads = [n for n in names if n.startswith("Spreads/")]
        assert spreads, "no spread"
        return {"verdict": "pass", "detail": f"{len(names)} entries, {len(spreads)} spreads"}

def dxf(path):
    lines = open(path, encoding="utf-8").read().split("\n")
    pairs = [(int(lines[i].strip()), lines[i + 1].strip()) for i in range(0, len(lines) - 1, 2) if lines[i].strip()]
    assert pairs[-1] == (0, "EOF"), "no EOF"
    section, count = None, 0
    for index, (code, value) in enumerate(pairs):
        if (code, value) == (0, "SECTION"):
            section = pairs[index + 1][1]
        elif (code, value) == (0, "ENDSEC"):
            section = None
        elif code == 0 and section == "ENTITIES" and value not in ("VERTEX", "SEQEND"):
            count += 1
    assert count > 0, "no entity"
    return {"verdict": "pass", "detail": f"{count} entities (own group-code parser, not a third-party reader)"}

def step(path):
    text = open(path, encoding="utf-8").read()
    assert text.startswith("ISO-10303-21;") and text.rstrip().endswith("END-ISO-10303-21;"), "envelope"
    body = re.sub(r"'(?:[^']|'')*'", "''", text.split("DATA;", 1)[1].split("ENDSEC;", 1)[0])
    defined = re.findall(r"#(\d+)\s*=", body)
    dangling = set(re.findall(r"#(\d+)", body)) - set(defined)
    assert defined and len(defined) == len(set(defined)) and not dangling, f"instances={len(defined)} dangling={len(dangling)}"
    return {"verdict": "pass", "detail": f"{len(defined)} instances (structure only, not a STEP kernel)"}

def dwg(path):
    head = open(path, "rb").read(6)
    assert re.fullmatch(rb"AC10\d\d", head), f"header {head!r}"
    return {"verdict": "unverified", "detail": f"header {head.decode()} only: no independent DWG reader installed"}

def package(path):
    if zipfile.is_zipfile(path):
        with zipfile.ZipFile(path) as z:
            assert z.testzip() is None and z.namelist(), "corrupt or empty zip"
            return {"verdict": "pass", "detail": f"zip with {len(z.namelist())} entries"}
    json.load(open(path, encoding="utf-8"))
    return {"verdict": "pass", "detail": "JSON document"}

try:
    print(json.dumps({"idml": idml, "dxf": dxf, "step": step, "dwg": dwg, "package": package}[sys.argv[1]](sys.argv[2])))
except Exception as error:
    print(json.dumps({"verdict": "fail", "detail": f"{type(error).__name__}: {error}"[:300]}))
