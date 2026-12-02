import hashlib
from pathlib import Path
import sys
import pdfplumber

path = Path(sys.argv[1])
with pdfplumber.open(path) as document:
    text = '\n'.join(page.extract_text() or '' for page in document.pages)
    if not document.pages or any(marker.casefold() not in text.casefold() for marker in sys.argv[2:]):
        raise ValueError('Missing pages or expected assignment content')
    print(f'{path.name}: {len(document.pages)} pages; {len(text)} extracted characters; SHA-256 {hashlib.sha256(path.read_bytes()).hexdigest()}')
