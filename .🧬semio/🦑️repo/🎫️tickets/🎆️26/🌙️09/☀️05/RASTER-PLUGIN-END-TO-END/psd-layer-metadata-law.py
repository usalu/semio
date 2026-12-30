"""🧪️ Runs neutral metadata vectors against the bounded Rust projection harness."""
import json
import math
import subprocess
from pathlib import Path

ticket = Path(__file__).parent
law = json.loads((ticket / "psd-layer-metadata.json").read_text())
binary = ticket / "🗑️generated/psd-layer-metadata-harness"
cases = list(law["cases"])
cases.extend({"id": f"blend-{tag}", "kind": "pixel", "blend": tag, "expect": {"visible": True, "alphaLocked": False, "locked": False, "mode": mode, "losses": []}} for tag, mode in law["supportedBlends"])
checks = 0
for case in cases:
    rect = case.get("rect", [0, 0, 1, 1])
    origin = case.get("canvas", [0, 0])
    mask = case.get("mask")
    blocks = ";".join(block["key"].encode().hex() + ":" + bytes(block["data"]).hex() for block in case.get("blocks", []))
    planes = ",".join(map(str, case.get("planes", [])))
    for budget in law["budgets"]:
        args = [budget, case["kind"], *rect, *origin, case.get("opacity", 255), case.get("flags", 0), case.get("blend", "norm").encode().hex(), int(case.get("clipping", False)), mask["flags"] if mask else "-", mask["outside"] if mask else 0, bytes(mask.get("parameters", [])).hex() if mask else "", planes, blocks, case.get("cancelAfter", -1), case.get("maximumBlocks", 64), case.get("maximumPlanes", 64)]
        result = subprocess.run([str(binary), *map(str, args)], text=True, capture_output=True, check=True)
        fields = result.stdout.strip().split("|")
        if "error" in case:
            assert fields == [case["error"]], (case["id"], budget, fields)
        else:
            assert len(fields) == 13 and fields[0] == "ok", (case["id"], budget, fields)
            _, visible, alpha, locked, clipping, mode, x, y, mask_text, losses, opacity, left, top = fields
            expected = case["expect"]
            assert [bool(int(visible)), None if alpha == "-" else bool(int(alpha)), bool(int(locked)), bool(int(clipping)), mode, losses.split(",") if losses else []] == [expected["visible"], expected["alphaLocked"], expected["locked"], case.get("clipping", False), expected["mode"], expected["losses"]], (case["id"], budget, fields)
            assert math.isclose(float(opacity), case.get("opacity", 255) / 255, abs_tol=1e-6)
            assert [int(left), int(top)] == [rect[1], rect[0]]
            wanted = [origin[0] + (rect[1] + rect[3]) / 2, origin[1] + (rect[0] + rect[2]) / 2] if case["kind"] == "pixel" else [0, 0]
            assert [float(x), float(y)] == wanted
            if mask:
                assert mask_text == f"{int(not bool(mask['flags'] & 2))}:{mask['outside']}"
            else:
                assert mask_text == "-:-"
        checks += 1
print(f"{checks} bounded PSD metadata runs passed against live PSD schema and Raster-field stubs")
