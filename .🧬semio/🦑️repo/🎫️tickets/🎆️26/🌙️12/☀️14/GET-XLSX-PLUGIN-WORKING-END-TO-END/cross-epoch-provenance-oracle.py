import json
from pathlib import Path
from openpyxl.utils.datetime import WINDOWS_EPOCH, MAC_EPOCH, from_excel

case = json.loads((Path(__file__).parent / "cross-epoch-provenance.json").read_text())
assert case["format"] is None and case["sourceDate1904"] != case["targetDate1904"]
array = case["arrays"][0]
value = case["cells"][0][1]
assert not (array["top"] <= 0 <= array["bottom"] and array["left"] <= 1 <= array["right"])
assert from_excel(value, WINDOWS_EPOCH) != from_excel(value, MAC_EPOCH)
assert value == 23 and case["expected"] == "refuse-unavailable-source-number-format"
print("format-null array plus outside number is epoch-ambiguous without its source format")
