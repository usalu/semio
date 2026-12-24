"""✂️ Takes the stdio carrier edges out of the frozen copy ~/.lp/src while the live tree references `🚚️carrier` without containing it. Writes nothing outside the copy. Usage: lowpoly-unflight.py"""
import os
import re

ROOT = os.path.expanduser("~/.lp/src/✏️s/🔌️plugins/🗄️stdio")
if not os.path.exists(os.path.join(ROOT, "📇️registry/🚚️carrier/🦀️.rs")):
    for folder, folders, files in os.walk(ROOT):
        folders[:] = [name for name in folders if name != "node_modules"]
        for name in files:
            if not name.endswith(".rs"):
                continue
            path = os.path.join(folder, name)
            text = open(path, encoding="utf-8").read()
            if "carrier" not in text:
                continue
            cut = re.sub(r"(?ms)^[ \t]*//#region 🚚️Carrier\b.*?^[ \t]*//#endregion 🚚️Carrier[^\n]*\n", lambda found: "" if "contract::carrier" in found[0] or "carrier_io" in found[0] else found[0], text)
            cut = re.sub(r"(?m)^[^\n]*register_io_entries\([^\n]*carrier_entries\(\)\)\?;[^\n]*\n", "", cut)
            cut = cut.replace('#[path = "🚚️carrier/🦀️.rs"]\npub mod carrier;\n', "")
            cut = re.sub(r"(?m)^pub use [^\n]*\bcarrier_entries\b[^\n]*$", lambda found: re.sub(r"\b(carrier_entries|\w+Carrier)\b(, )?", "", found[0]).replace(", }", "}"), cut)
            if cut != text:
                open(path, "w", encoding="utf-8").write(cut)
                print(path)
