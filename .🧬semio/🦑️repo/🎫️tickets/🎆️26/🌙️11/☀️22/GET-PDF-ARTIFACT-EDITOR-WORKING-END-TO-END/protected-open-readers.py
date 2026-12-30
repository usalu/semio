"""🔐️ Build marked password fixtures and verify protected editor downloads."""
from hashlib import sha256
from io import BytesIO
import json
from pathlib import Path
import sys
import pymupdf
from pypdf import PdfReader

PASSWORD = "user"
MARKER = "Plain Page"

def fixtures(folder):
    """📄️ Create one page for each supported test format."""
    folder.mkdir(parents=True, exist_ok=True)
    for name, encryption in (("encrypted-aes256", pymupdf.PDF_ENCRYPT_AES_256),
                             ("encrypted-rc4", pymupdf.PDF_ENCRYPT_RC4_128)):
        with pymupdf.open() as document:
            document.new_page().insert_text((72, 90), MARKER)
            document.set_metadata({"title": "Protected sample"})
            document.save(folder / (name + ".pdf"), encryption=encryption, user_pw=PASSWORD, owner_pw="fixture-owner")

def verify(path, title):
    """📚️ Require both readers to authenticate and preserve the original content and saved title."""
    source = path.read_bytes()
    reader = PdfReader(BytesIO(source), strict=True)
    if not reader.is_encrypted or reader.decrypt("") or reader.decrypt("wrong"):
        raise ValueError("pypdf did not enforce password protection")
    if not reader.decrypt(PASSWORD) or len(reader.pages) != 1 or MARKER not in reader.pages[0].extract_text() or reader.metadata.title != title:
        raise ValueError("pypdf rejected protected content or title")
    with pymupdf.open(stream=source, filetype="pdf") as document:
        if not document.needs_pass or document.authenticate("") or document.authenticate("wrong"):
            raise ValueError("PyMuPDF did not enforce password protection")
        if not document.authenticate(PASSWORD) or len(document) != 1 or MARKER not in document[0].get_text() or document.metadata["title"] != title:
            raise ValueError("PyMuPDF rejected protected content or title")
    return {"readers": ["pypdf", "PyMuPDF"], "passwordRequired": True, "pages": 1, "sha256": sha256(source).hexdigest()}

if __name__ == "__main__":
    command, path, *args = sys.argv[1:]
    if command == "fixtures" and not args:
        fixtures(Path(path))
    elif command == "verify" and len(args) == 1:
        print(json.dumps(verify(Path(path), args[0])))
    else:
        raise SystemExit("Protected fixture operation not supported")
