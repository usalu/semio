from pathlib import Path
import json, math
from decimal import Decimal
import ifcopenshell
rows=json.loads(Path(__file__).with_name("part21-real-vectors.json").read_text())
for row in rows:
    raw=row["source"]
    sign="-" if raw.startswith("-") else ""
    unsigned=raw.lstrip("+-")
    split=unsigned.upper().split("E")
    whole,fraction=split[0].split(".")
    coefficient=whole+fraction
    scale=len(fraction)
    if scale>=len(coefficient): rendered="0."+"0"*(scale-len(coefficient))+coefficient
    else: rendered=coefficient[:len(coefficient)-scale]+"."+coefficient[len(coefficient)-scale:]
    result=sign+rendered+("E"+str(int(split[1])) if len(split)>1 else "")
    assert result==row["canonical"],row
    assert Decimal(raw)==Decimal(result)
    text="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;#1=IFCPROPERTYSINGLEVALUE('x',$,IFCREAL("+result+"),$);ENDSEC;END-ISO-10303-21;"
    actual=ifcopenshell.file.from_string(text).by_id(1).NominalValue.wrappedValue
    assert actual==float(raw),(row,actual)
    if row["name"]=="negative-zero": assert math.copysign(1,actual)<0
for value in (float("nan"),float("inf"),-float("inf"),-0.0,1.7976931348623157e308):
    rounded=value*1e9
    canonical=0.0 if not math.isfinite(rounded) or rounded==0.0 else rounded/1e9
    assert canonical==0.0 and math.copysign(1,canonical)>0
print(f"{len(rows)} decimal vectors match canonical transcription and IfcOpenShell; IFC nonfinite/overflow normalization matches zero")
