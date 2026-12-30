"""🧪 Checks ordinary attachment source, Save and download against two readers."""
import contextlib
import importlib.util
import io
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location("attachment_neutral", HERE / "attachment-neutral.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

with tempfile.TemporaryDirectory(prefix="ordinary-oracle-", dir=HERE / "🗑️generated") as temporary:
    root = Path(temporary)
    folder = root / "fixtures"
    with contextlib.redirect_stdout(io.StringIO()):
        module.fixture(folder)
        with module.pymupdf.open(folder / "attachment-source.pdf") as document:
            document.embfile_add(module.ADDED, module.contents(folder)[module.ADDED], filename=module.ADDED)
            document.save(root / "added.pdf")
        module.check(folder, root / "added.pdf", "added")
        with module.pymupdf.open(root / "added.pdf") as document:
            document.embfile_del(module.ORIGINAL)
            document.save(root / "removed.pdf")
        module.check(folder, root / "removed.pdf", "removed")
        reopened = root / "download.bin"
        with module.pymupdf.open(root / "removed.pdf") as document:
            reopened.write_bytes(document.embfile_get(module.ADDED))
        module.downloaded(folder, module.ADDED, reopened)
        reopened.write_bytes(b"tamper")
        try:
            module.downloaded(folder, module.ADDED, reopened)
        except AssertionError:
            pass
        else:
            raise AssertionError("tampered download was accepted")
print("both PDF readers accepted source/add/remove and rejected tampered download")
