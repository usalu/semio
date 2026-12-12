import runpy
from pathlib import Path
from pypdf import PdfReader, PdfWriter

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
reference = generated / "acceptance-1796802184244-64b136ad" / "Family-House-sheets.pdf"
inspect = runpy.run_path(str(ticket / "bim-house-exports-oracle.py"))["inspect_pdf"]
output = generated / "house-content-preview"
fixture = PdfReader(reference, strict=True)

blank = PdfWriter()
for page in fixture.pages:
    blank.add_blank_page(float(page.mediabox.width), float(page.mediabox.height))
blank_file = output / "blank-control.pdf"
blank.write(blank_file)

reordered = PdfWriter()
for index in (1, 0, 2):
    reordered.add_page(fixture.pages[index])
reordered_file = output / "reordered-control.pdf"
reordered.write(reordered_file)

text = PdfWriter()
for page in fixture.pages:
    copied = text.add_page(page)
    contents = copied.get_contents()
    allowed = {b"BT", b"ET", b"Tf", b"Tm", b"Td", b"TD", b"Tj", b"TJ", b"T*", b"TL", b"q", b"Q", b"cm"}
    contents.operations = [(operands, operator) for operands, operator in contents.operations if operator in allowed]
    copied.replace_contents(contents)
text_file = output / "text-control.pdf"
text.write(text_file)

assert len(inspect(reference)) == 3
for control, message in ((blank_file, "authored text"), (reordered_file, "authored text"), (text_file, "paint operations")):
    try:
        inspect(control)
    except ValueError as error:
        assert message in str(error), (control.name, str(error))
    else:
        raise AssertionError(f"PDF gate accepted {control.name}")
print("Retained House passed; blank, reordered and text-only controls were rejected.")
