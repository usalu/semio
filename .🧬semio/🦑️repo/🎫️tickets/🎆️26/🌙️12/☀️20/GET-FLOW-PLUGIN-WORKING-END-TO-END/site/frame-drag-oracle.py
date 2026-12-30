from pathlib import Path
import json

fixture = json.loads(Path(__file__).with_name("frame-drag.cases.json").read_text())
def contained(frame, x, y):
    return frame["x"] <= x <= frame["x"] + frame["width"] and frame["y"] <= y <= frame["y"] + frame["height"]
def members(state, frame_id):
    frame = next((a for a in state["annotations"] if a["id"] == frame_id and a["kind"] == "canvasFrame"), None)
    if frame is None:
        return []
    result = {frame_id}
    for node in state["nodes"]:
        if contained(frame, node["x"], node["y"]):
            result.add(node["id"])
    for annotation in state["annotations"]:
        if annotation["id"] == frame_id:
            continue
        x, y, w, h = (annotation[k] for k in ("x", "y", "width", "height"))
        inside = contained(frame, x + w / 2, y + h / 2) if annotation["kind"] == "canvasComment" else contained(frame, x, y) and contained(frame, x + w, y + h) and w * h < frame["width"] * frame["height"]
        if inside:
            result.add(annotation["id"])
    return sorted(result)
seen = set()
for row in fixture["cases"]:
    assert row["id"] not in seen
    seen.add(row["id"])
    start, end = members(row["down"], row["frame"]), members(row["release"], row["frame"])
    assert start == row["expected"]["down"] and end == row["expected"]["release"], row["id"]
    assert ("commit" if start and start == end else "refuse") == row["expected"]["policy"], row["id"]
print(f"Independent geometry reference passed: {len(seen)} cases")
