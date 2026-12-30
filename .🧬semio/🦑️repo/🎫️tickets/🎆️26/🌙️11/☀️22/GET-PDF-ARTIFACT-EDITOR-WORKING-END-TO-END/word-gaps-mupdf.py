"""🕳️ Checks the `mupdf` output recorded by every `wordGaps` case of `copied-word-gaps.patch` against MuPDF itself: word-gaps-mupdf.py"""
import json, pathlib, re, fitz

patch = (pathlib.Path(__file__).parent / "copied-word-gaps.patch").read_text(encoding="utf-8")
cases = json.loads(re.search(r'^\+\s*"wordGaps": (.*),$', patch, re.M).group(1))


def document(content):
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
               b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 300] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>",
               b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>", b"<< /Length %d >>\nstream\n%s\nendstream" % (len(content), content)]
    body, offsets = b"%PDF-1.7\n", []
    for number, value in enumerate(objects, 1):
        offsets.append(len(body))
        body += b"%d 0 obj\n%s\nendobj\n" % (number, value)
    start = len(body)
    body += b"xref\n0 6\n0000000000 65535 f \n" + b"".join(b"%010d 00000 n \n" % offset for offset in offsets)
    return fitz.open(stream=body + b"trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % start, filetype="pdf")


differences = [(case["name"], case["mupdf"], read) for case in cases if (read := document(case["content"].encode())[0].get_text().strip()) != case["mupdf"]]
print(f"{len(cases)} cases, {len(differences)} differ", *differences, sep="\n")
