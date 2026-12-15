"""🐍️ Independent oracle for the resize-input shrink, change-model narrowing and resize-output grow vectors.

Recomputes every `after` document from `before` and the mutation using only the documented laws (top-left crop/pad
with index 0, absolute model replacement, output replacement that keeps in-bounds pins) and never reads Rust.
Run: python3 oracle.py
"""
import base64
import json
import pathlib

HERE = pathlib.Path(__file__).parent


def apply(before, mutation):
    after = json.loads(json.dumps(before))
    (kind, payload), = mutation.items()
    if kind == "ResizeInput":
        w, h = before["input"]["width"], before["input"]["height"]
        tw, th = payload["width"], payload["height"]
        src = base64.b64decode(before["input"]["pixels"])
        out = bytearray(tw * th)
        for y in range(min(h, th)):
            for x in range(min(w, tw)):
                out[y * tw + x] = src[y * w + x]
        after["input"].update(width=tw, height=th, pixels=base64.b64encode(bytes(out)).decode())
    elif kind == "ChangeModel":
        model = {"patternSize": payload["patternSize"], "symmetry": payload["symmetry"], "periodicInput": payload["periodicInput"]}
        if payload["ground"] is not None:
            model["ground"] = payload["ground"]
        after["model"] = model
    elif kind == "ResizeOutput":
        after["output"] = {"width": payload["width"], "height": payload["height"], "periodic": payload["periodic"]}
        after["pinned"] = [pin for pin in before["pinned"] if pin["x"] < payload["width"] and pin["y"] < payload["height"]]
    else:
        raise SystemExit(f"unknown mutation {kind}")
    return after


def main():
    cases = json.loads((HERE / "🔣️.json").read_text(encoding="utf-8"))["cases"]
    for case in cases:
        got = apply(case["before"], case["mutation"])
        assert got == case["after"], f"{case['id']}: oracle disagrees with the committed vector"
    print(f"ok: {len(cases)} vectors")


if __name__ == "__main__":
    main()
