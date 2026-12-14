from pathlib import Path
import json
import ifcopenshell

rows=json.loads(Path(__file__).with_name("part21-escape-vectors.json").read_text())
def legacy(text):
    out=[]
    run=[]
    slash=chr(92)
    def flush():
        if run:
            wide=any(ord(c)>0xffff for c in run)
            out.append(slash+("X4" if wide else "X2")+slash)
            out.extend(format(ord(c),"08X" if wide else "04X") for c in run)
            out.append(slash+"X0"+slash)
            run.clear()
    for c in text:
        if c=="'": flush();out.append("''")
        elif c==slash: flush();run.append(c);flush()
        elif 32<=ord(c)<=126: flush();out.append(c)
        else: run.append(c)
    flush()
    return "".join(out)
for row in rows:
    assert legacy(row["input"])==row["escaped"],row["name"]
    text="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;#1=IFCPROPERTYSINGLEVALUE('x',$,IFCLABEL('"+row["escaped"]+"'),$);ENDSEC;END-ISO-10303-21;"
    actual=ifcopenshell.file.from_string(text).by_id(1).NominalValue.wrappedValue
    assert actual==row["input"],(row["name"],repr(actual),repr(row["input"]))
print(f"{len(rows)} canonical vectors match legacy and IfcOpenShell round trip")
