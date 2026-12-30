"""Exercise the saved-file cross-epoch browser oracle with independent XLSX files."""
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory
import runpy
import sys
from openpyxl import Workbook
from openpyxl.utils.datetime import MAC_EPOCH, WINDOWS_EPOCH

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
original = sys.argv
with TemporaryDirectory(dir=generated) as directory:
    path = Path(directory) / "case.xlsx"
    def run(mode, accepted):
        sys.argv = [str(ticket / "format-browser-oracle.py"), str(path), mode]
        try:
            with redirect_stdout(StringIO()):
                runpy.run_path(sys.argv[0], run_name="__main__")
        except SystemExit as result:
            assert accepted and result.code == 0
        except (AssertionError, KeyError):
            assert not accepted
        else:
            raise AssertionError("oracle did not terminate")
    book = Workbook()
    book.epoch = MAC_EPOCH
    sheet = book.active
    sheet["D3"] = 43830.5
    sheet["D3"].number_format = "mm-dd-yy"
    sheet["E3"] = 123.5
    sheet["F3"] = 0.75
    sheet["F3"].number_format = "h:mm:ss"
    book.save(path)
    run("cross-epoch", True)
    sheet["D3"] = 45292.5
    book.save(path)
    run("cross-epoch", False)
    sheet["D3"] = 43830.5
    sheet["F3"].number_format = "General"
    book.save(path)
    run("cross-epoch", False)
    sheet["F3"].number_format = "h:mm:ss"
    book.epoch = WINDOWS_EPOCH
    book.save(path)
    run("cross-epoch", False)
    book.epoch = MAC_EPOCH
    for key in ("D3", "E3", "F3"):
        del sheet[key]
    book.save(path)
    run("cross-epoch-undo", True)
    sheet["E3"] = 1
    book.save(path)
    run("cross-epoch-undo", False)
sys.argv = original
print("cross-epoch saved-file oracle passed positive, wrong-value/style/epoch and undo laws")
