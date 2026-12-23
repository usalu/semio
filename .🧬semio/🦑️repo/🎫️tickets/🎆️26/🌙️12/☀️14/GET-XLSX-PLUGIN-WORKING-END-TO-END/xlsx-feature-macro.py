"""Turns a workbook into a macro-enabled one with a stand-in macro project, to see that saving keeps it. Usage: python -I xlsx-feature-macro.py in.xlsx out.xlsm"""

import sys
import zipfile

source, target = sys.argv[1:3]
with zipfile.ZipFile(source) as read, zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as write:
    for name in read.namelist():
        data = read.read(name)
        if name == "[Content_Types].xml":
            data = data.replace(b"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml", b"application/vnd.ms-excel.sheet.macroEnabled.main+xml")
            data = data.replace(b"</Types>", b'<Default Extension="bin" ContentType="application/vnd.ms-office.vbaProject"/></Types>')
        if name == "xl/_rels/workbook.xml.rels":
            data = data.replace(b"</Relationships>", b'<Relationship Id="rIdMacro" Type="http://schemas.microsoft.com/office/2006/relationships/vbaProject" Target="vbaProject.bin"/></Relationships>')
        write.writestr(name, data)
    write.writestr("xl/vbaProject.bin", b"semio stand-in macro project")
