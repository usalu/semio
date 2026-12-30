from pathlib import Path
import base64
import json
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, DictionaryObject, NameObject, TextStringObject

ticket = Path(__file__).parent
fixture_path = Path("✏️s/🔌️plugins/📑️tender/🧪️tests/pdf-files.json")
fixture = json.loads(fixture_path.read_text())
output = ticket / "🗑️generated/pdf-files" / fixture["root"]
writer = PdfWriter()
writer.add_blank_page(240, 120)
expected = {}
for index, case in enumerate(fixture["files"]):
    if case.get("source"):
        content = (fixture_path.parent / case["source"]).read_bytes()
    elif case.get("base64"):
        content = base64.b64decode(case["base64"])
    else:
        content = case["text"].encode("utf-8")
    expected[case["name"]] = content
    attachment = writer.add_attachment(f"name-tree-key-{index}", content)
    spec = attachment.pdf_object
    spec[NameObject("/F")] = TextStringObject(f"legacy-alias-{index}")
    spec[NameObject("/UF")] = TextStringObject(case["name"])
    compressed = writer._add_object(attachment._embedded_file.flate_encode())
    spec[NameObject("/EF")] = DictionaryObject({NameObject("/F"): compressed, NameObject("/UF"): compressed})

tree = writer._root_object["/Names"]["/EmbeddedFiles"]
items = list(tree.pop(NameObject("/Names")))
children = []
for i in range(0, len(items), 2):
    key, value = items[i:i+2]
    node = DictionaryObject({
        NameObject("/Limits"): ArrayObject([key, key]),
        NameObject("/Names"): ArrayObject([key, value]),
    })
    children.append(writer._add_object(node))
tree[NameObject("/Kids")] = ArrayObject(children)
writer.add_js("app.alert('inactive fixture')")
with output.open("wb") as file:
    writer.write(file)
seen = {file.alternative_name: file.content for file in PdfReader(output).attachment_list}
assert seen == expected
assert b"/Filter /FlateDecode" in output.read_bytes()
print("pypdf independently verified", len(seen), "compressed nested name-tree files:", output)

from pikepdf import ObjectStreamMode, Pdf
repacked = output.with_name("repacked-attachments.pdf")
with Pdf.open(output) as pdf:
    pdf.save(repacked, object_stream_mode=ObjectStreamMode.generate, compress_streams=True)
assert b"/Type /XRef" in repacked.read_bytes()
assert b"/Type /ObjStm" in repacked.read_bytes()
seen = {file.alternative_name: file.content for file in PdfReader(repacked).attachment_list}
assert seen == expected
print("QPDF repacked the same attachments with object and xref streams:", repacked)

incremental = output.with_name("incremental-attachments.pdf")
writer = PdfWriter(repacked, incremental=True)
writer.add_metadata({"/Title": "Incremental resave"})
with incremental.open("wb") as file:
    writer.write(file)
assert incremental.read_bytes().startswith(repacked.read_bytes())
seen = {file.alternative_name: file.content for file in PdfReader(incremental).attachment_list}
assert seen == expected
print("pypdf independently verified an incremental update over the QPDF repack:", incremental)
