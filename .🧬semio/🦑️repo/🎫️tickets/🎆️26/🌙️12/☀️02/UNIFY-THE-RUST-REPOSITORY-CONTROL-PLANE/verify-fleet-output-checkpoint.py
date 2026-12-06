"""🌊 Derive stream checkpoint witnesses using Python's standard UTF-8 decoder."""

import base64
import codecs
import json
import re
import sys


fixture = json.load(sys.stdin)
checkpoints = {}
for case in fixture["cases"]:
    decoder = codecs.getincrementaldecoder("utf-8")("replace")
    offset = 0
    expected = []
    for index, frame in enumerate(case["frames"]):
        if set(frame) != {"version", "nonce", "index", "offset", "origin", "data", "last"}:
            break
        if (type(frame["version"]) is not int or frame["version"] != fixture["version"]
                or frame["nonce"] != fixture["nonce"]
                or type(frame["index"]) is not int or frame["index"] != index
                or type(frame["offset"]) is not int or frame["offset"] != offset
                or not isinstance(frame["origin"], str) or not frame["origin"]
                or type(frame["last"]) is not bool):
            break
        encoded = frame["data"]
        if not isinstance(encoded, str) or re.fullmatch(r"[A-Za-z0-9+/]*={0,2}", encoded) is None:
            break
        encoded = encoded.rstrip("=")
        if len(encoded) % 4 == 1:
            encoded = encoded[:-1]
        data = base64.b64decode(encoded + "=" * (-len(encoded) % 4), validate=True)
        offset += len(data)
        decoder.decode(data, final=False)
        pending, _ = decoder.getstate()
        expected.append({"pending": list(pending), "started": offset > len(pending)})
        if frame["last"]:
            break
    assert offset == case["expected"]["bytes"], case["name"]
    checkpoints[case["name"]] = expected

json.dump(checkpoints, sys.stdout, ensure_ascii=False)
