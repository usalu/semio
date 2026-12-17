"""📚️ Compare the worksheet shared-string fixture with openpyxl."""

from io import BytesIO
import json
from pathlib import Path
import sys

from openpyxl.reader.strings import read_string_table
from openpyxl.xml.functions import fromstring


law = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
assert read_string_table(BytesIO(law["table"].encode())) == law["text"]
malformed = law["table"].replace("<t>offscreen</t>", law["invalid"])
try:
    fromstring(malformed.encode())
except ValueError:
    pass
except SyntaxError:
    pass
else:
    raise AssertionError("an unbound rich-string prefix was accepted")
print("openpyxl verified logical shared-string order, rich text and malformed-prefix refusal")
