"""🧪 Verify original shared-cell revision with the actual replacement cursor."""
from pathlib import Path
source = Path(__file__).with_name("audit-xlsx-replacement-shared-revision.py")
script = source.read_text()
start = script.index("cases = [")
end = script.index("\ntests=[]", start)
case = "<worksheet><sheetData><row><c r=\"A1\" t=\"s\"><v>0</v></c></row></sheetData></worksheet>"
script = script[:start] + "checks=checks.replace(\"after:Ref{value:at(&after,&path),id:3}\", \"after:Ref{value:at(&before,&path),id:2}\")\ncases = [(" + repr(case) + "," + repr(case) + ",True)]" + script[end:]
exec(compile(script, str(source), "exec"), {"__file__": str(source), "__name__": "__main__"})
