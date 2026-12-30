"""🧪️ Exercise the ZIP oracle against independent good and defective archives."""
import pathlib
import sys
import zipfile

sys.dont_write_bytecode = True
from importlib.machinery import SourceFileLoader

oracle = SourceFileLoader("image_export_neutral", str(pathlib.Path(__file__).with_name("image-export-neutral.py"))).load_module()
folder = pathlib.Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
oracle.make(folder)
a = (folder / "source-1.jpg").read_bytes()
b = (folder / "source-2.jpg").read_bytes()
for name, data, valid in (("good", [a, b], True), ("duplicate", [a, a], False), ("missing", [a], False), ("corrupt", [a, b[:30]], False)):
    path = folder / (name + ".zip")
    with zipfile.ZipFile(path, "w") as archive:
        for index, value in enumerate(data):
            archive.writestr(str(index) + ".jpg", value)
    try:
        oracle.verify(folder, path)
    except (AssertionError, ValueError, RuntimeError):
        if valid:
            raise
    else:
        assert valid, name + " unexpectedly accepted"
print("positive and three negative ZIP cases passed")
