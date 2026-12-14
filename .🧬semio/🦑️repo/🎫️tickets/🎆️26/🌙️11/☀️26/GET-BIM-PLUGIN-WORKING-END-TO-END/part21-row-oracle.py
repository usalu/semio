from pathlib import Path
import json
import ifcopenshell
rows=json.loads(Path(__file__).with_name("part21-row-vectors.json").read_text())
def escape(value):
    out=[]; run=[]; slash=chr(92)
    def flush():
        if run:
            wide=any(ord(c)>0xffff for c in run)
            out.append(slash+("X4" if wide else "X2")+slash)
            out.extend(format(ord(c),"08X" if wide else "04X") for c in run)
            out.append(slash+"X0"+slash);run.clear()
    for char in value:
        if char=="'": flush();out.append("''")
        elif char==slash: flush();run.append(char);flush()
        elif 32<=ord(char)<=126: flush();out.append(char)
        else: run.append(char)
    flush();return "".join(out)
def argument(row):
    kind,value=row
    if kind=="str":
        escaped=escape(value)
        return "'"+escaped+"'"
    if kind=="ref": return "#"+str(value)
    if kind=="int": return str(value)
    return {"unset":"$","derived":"*"}[kind]
for row in rows:
    expected="#"+str(row["id"])+"="+row["entity"]+"("+",".join(map(argument,row["args"]))+");"+chr(10)
    assert expected==row["expected"],row
text="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC2X3'));ENDSEC;DATA;"+''.join(row["expected"] for row in rows[:3])+"ENDSEC;END-ISO-10303-21;"
model=ifcopenshell.file.from_string(text)
assert model.by_id(1).FamilyName=="Ä😀"
assert model.by_id(2).Name=="O'Brien"
assert model.by_id(3).ThePerson.id()==1 and model.by_id(3).TheOrganization.id()==2
print(f"{len(rows)} row vectors match independent punctuation; 3 IFC rows round-trip through IfcOpenShell")
