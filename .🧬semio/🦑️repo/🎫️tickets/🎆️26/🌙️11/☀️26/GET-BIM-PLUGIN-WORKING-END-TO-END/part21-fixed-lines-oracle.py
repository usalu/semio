from pathlib import Path
import json, ifcopenshell
lines=json.loads(Path(__file__).with_name("part21-fixed-lines.json").read_text())
assert lines == ["ISO-10303-21;","HEADER;","ENDSEC;","DATA;","ENDSEC;","END-ISO-10303-21;"]
for eol in ("\n","\r\n"):
    header=["FILE_DESCRIPTION((''),'2;1');","FILE_NAME('','',(''),(''),'','','');","FILE_SCHEMA(('IFC2X3'));"]
    text=eol.join(lines[:2]+header+lines[2:4]+["#1= IFCCARTESIANPOINT((1.,2.));"]+lines[4:])+eol
    assert list(ifcopenshell.file.from_string(text).by_id(1).Coordinates)==[1.,2.]
    assert text.endswith(("END-ISO-10303-21;"+eol))
print("six fixed section lines with LF and CRLF accepted by IfcOpenShell")
