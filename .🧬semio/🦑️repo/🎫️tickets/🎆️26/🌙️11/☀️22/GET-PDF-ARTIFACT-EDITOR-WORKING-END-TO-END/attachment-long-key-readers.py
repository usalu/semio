import io
import json
from pathlib import Path
from pypdf import PdfReader, PdfWriter
import fitz

spec = json.loads(Path(__file__).with_name("attachment-long-key-cases.json").read_text())
payload = bytes.fromhex(spec["payloadHex"])
for n in spec["nameLengths"]:
    name = "a" * n
    writer = PdfWriter()
    writer.add_blank_page(width=72, height=72)
    writer.add_attachment(name, payload)
    out = io.BytesIO()
    writer.write(out)
    pdf = out.getvalue()
    reader = PdfReader(io.BytesIO(pdf))
    names = reader.trailer["/Root"]["/Names"]["/EmbeddedFiles"]["/Names"]
    assert str(names[0]) == name
    stream = names[1].get_object()["/EF"]["/F"].get_object().get_data()
    assert stream == payload
    with fitz.open(stream=pdf, filetype="pdf") as doc:
        assert doc.embfile_names() == [name]
        assert doc.embfile_get(name) == payload
    print(json.dumps({"keyBytes":len(name.encode()),"payloadBytes":len(payload),"pypdf":True,"mupdf":True}))
