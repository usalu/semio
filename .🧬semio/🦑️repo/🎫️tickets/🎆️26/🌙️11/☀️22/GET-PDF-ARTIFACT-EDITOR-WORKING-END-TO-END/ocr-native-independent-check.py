"""🧪 Check neutral OCR operator, affine, and commit-refusal vectors."""
import json
from pathlib import Path

cases = json.loads(Path(__file__).with_name("ocr-native-mutation-cases.json").read_text())["cases"]
for case in cases:
    expected = case["expected"]
    if case["id"] == "state-and-undo":
        mode, stack, seen, extracted, visible = 0, [], [], [], []
        for op in case["source"] + case["ocr"] + [case["sentinel"]]:
            kind = op["op"]
            if kind == "q":
                stack.append(mode)
            elif kind == "Q":
                assert stack
                mode = stack.pop()
            elif kind == "Tr":
                mode = op["mode"]
            elif kind == "Tj":
                extracted.append(op["text"])
                seen.append(mode)
            elif kind == "visible":
                assert mode != 3
                visible.append(op["text"])
                seen.append(mode)
        assert not stack
        assert seen == [expected["sourceMode"], expected["ocrMode"], expected["sentinelMode"]]
        assert extracted == expected["extract"] and visible == expected["visible"]
        assert (case["source"] + case["ocr"])[:len(case["source"])] == case["source"]
    elif case["id"] == "invalid-state":
        depth = 0
        for op in case["source"]:
            depth += (op["op"] == "q") - (op["op"] == "Q")
            if depth < 0:
                break
        assert depth < 0 and expected["reject"] == "unbalanced-graphics-state"
    elif case["id"] == "rotated-affine":
        x0, y0, x1, y1 = case["rasterBox"]
        a, b, c, d, e, f = case["pixelToPage"]
        corners = [[a*x+c*y+e, b*x+d*y+f] for x, y in ((x0,y0),(x1,y0),(x0,y1),(x1,y1))]
        assert corners == expected["pageCorners"]
    elif case["id"] == "stale-revision":
        assert case["sourceRevision"] != case["currentRevision"] and expected["historyTransactions"] == 0
    elif case["id"] == "unsupported-font":
        assert not case["fontRoundtrip"] and expected["historyTransactions"] == 0
    else:
        raise AssertionError(case["id"])
print(f"{len(cases)} independent OCR semantic vectors passed")
