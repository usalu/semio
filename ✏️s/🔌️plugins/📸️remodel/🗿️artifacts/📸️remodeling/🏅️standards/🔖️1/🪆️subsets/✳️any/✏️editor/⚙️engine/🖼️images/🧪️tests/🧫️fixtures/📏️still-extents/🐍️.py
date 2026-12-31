# 🛰️ The independent bound: a JPEG frame header (ITU T.81 B.2.2) stores height and width in two bytes each.
import json, pathlib, struct

for still in json.loads(pathlib.Path(__file__).with_name("🔣️.json").read_text())["stills"]:
    try:
        struct.pack(">HH", still["height"], still["width"])
        fits = True
    except struct.error:
        fits = False
    assert fits == still["accepted"], still
print("ok")
