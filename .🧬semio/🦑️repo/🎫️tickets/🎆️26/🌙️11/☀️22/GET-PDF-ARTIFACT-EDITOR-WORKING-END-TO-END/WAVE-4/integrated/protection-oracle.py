"""🔐️ pypdf oracle of the protection law: the file the Rust test wrote to `SEMIO_PDF_PROTECTION_OUTPUT` needs a password. Run: python 🐍️.py <directory>; AES needs `cryptography` beside `pypdf`."""
import json
import os
import sys

import pypdf

fixture = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "🧳️carry-export", "🧪️carry-export.json"), encoding="utf8"))["export"]
path = os.path.join(sys.argv[1], "protected.pdf")
assert pypdf.PdfReader(path).is_encrypted, "the file is not encrypted"
assert pypdf.PdfReader(path).decrypt("") == pypdf.PasswordType.NOT_DECRYPTED, "the file opens without a password"
for password in (fixture["password"], fixture["owner"]):
    reader = pypdf.PdfReader(path)
    assert reader.decrypt(password) != pypdf.PasswordType.NOT_DECRYPTED, "a set password is refused"
    assert "Secret" in reader.pages[0].extract_text()
print("protected.pdf needs a password; both set passwords open it")
