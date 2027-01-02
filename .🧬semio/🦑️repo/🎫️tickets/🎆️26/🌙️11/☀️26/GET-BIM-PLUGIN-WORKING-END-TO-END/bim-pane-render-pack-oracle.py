import json
import struct
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)

answers = []
for case in cases:
    tag = case["tag"]
    if tag == 0:
        data = bytes([0])
    else:
        request = case["request"]
        window = request["windowId"].encode("utf-8")
        kind = request["windowKindId"].encode("utf-8")
        data = struct.pack(
            "<BQ I Q Q Q Q",
            tag, int(request["activationGeneration"]), request["instanceId"],
            int(request["guestLifetime"]), request["transitionSequence"],
            request["paneEpoch"], request["refreshId"],
        )
        data += struct.pack("<H", len(window)) + window
        data += struct.pack("<H", len(kind)) + kind
        if tag in (3, 4):
            data += struct.pack("<QQ", case["revision"], int(case["patchSequence"]))
    answers.append({"name": case["name"], "hex": data.hex()})
print(json.dumps(answers, separators=(",", ":"), ensure_ascii=False))
