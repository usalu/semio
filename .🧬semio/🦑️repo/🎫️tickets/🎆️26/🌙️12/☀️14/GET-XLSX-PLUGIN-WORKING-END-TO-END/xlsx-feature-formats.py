"""The other files a person opens: from one plain workbook an .xlsm, .xltx and .xltm (content types and a stand-in macro project), an .xlsb-shaped package, a
password-protected file (the compound-file container Excel writes) and a damaged .xlsx. With `compare in out`, reports whether the macro project and the
workbook's content type came out byte for byte. Usage: python -I xlsx-feature-formats.py make plain.xlsx directory | compare in out"""

import re
import sys
import zipfile
from pathlib import Path

SHEET = b"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"
KINDS = {
    "xlsm": (b"application/vnd.ms-excel.sheet.macroEnabled.main+xml", True),
    "xltx": (b"application/vnd.openxmlformats-officedocument.spreadsheetml.template.main+xml", False),
    "xltm": (b"application/vnd.ms-excel.template.macroEnabled.main+xml", True),
}


def make(plain: str, directory: str) -> None:
    out = Path(directory)
    out.mkdir(parents=True, exist_ok=True)
    for extension, (kind, macros) in KINDS.items():
        with zipfile.ZipFile(plain) as read, zipfile.ZipFile(out / f"book.{extension}", "w", zipfile.ZIP_DEFLATED) as write:
            for name in read.namelist():
                data = read.read(name)
                if name == "[Content_Types].xml":
                    data = data.replace(SHEET, kind)
                    if macros:
                        data = data.replace(b"</Types>", b'<Default Extension="bin" ContentType="application/vnd.ms-office.vbaProject"/></Types>')
                if macros and name == "xl/_rels/workbook.xml.rels":
                    data = data.replace(b"</Relationships>", b'<Relationship Id="rIdMacro" Type="http://schemas.microsoft.com/office/2006/relationships/vbaProject" Target="vbaProject.bin"/></Relationships>')
                write.writestr(name, data)
            if macros:
                write.writestr("xl/vbaProject.bin", bytes(range(256)) * 8)
    with zipfile.ZipFile(out / "book.xlsb", "w") as write:
        write.writestr("[Content_Types].xml", '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="bin" ContentType="application/vnd.ms-excel.sheet.binary.macroEnabled.main"/></Types>')
        write.writestr("xl/workbook.bin", b"\x83\x01\x00" * 64)
    (out / "secret.xlsx").write_bytes(bytes.fromhex("d0cf11e0a1b11ae1") + bytes(504) + "EncryptedPackage".encode("utf-16-le") + bytes(1024))
    (out / "damaged.xlsx").write_bytes(Path(plain).read_bytes()[:700])


def parts(path: str):
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        types = archive.read("[Content_Types].xml")
        main = re.search(rb'PartName="/xl/workbook.xml"[^>]*ContentType="([^"]+)"|ContentType="([^"]+)"[^>]*PartName="/xl/workbook.xml"', types)
        return (archive.read("xl/vbaProject.bin") if "xl/vbaProject.bin" in names else None), (main.group(1) or main.group(2)).decode() if main else "(by default)"


if sys.argv[1] == "make":
    make(sys.argv[2], sys.argv[3])
else:
    (macro_in, kind_in), (macro_out, kind_out) = parts(sys.argv[2]), parts(sys.argv[3])
    print(f"vbaProject {'same bytes' if macro_in == macro_out else 'DIFFERS'} ({None if macro_in is None else len(macro_in)} -> {None if macro_out is None else len(macro_out)}); workbook content type {'same' if kind_in == kind_out else 'DIFFERS'}: {kind_in} -> {kind_out}")
