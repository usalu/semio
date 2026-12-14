import json
import struct

source = json.loads("[{\"kind\":\"unset\"},{\"kind\":\"integer\",\"value\":-7},{\"kind\":\"real\",\"value\":-0.0},{\"kind\":\"reference\",\"value\":12}]")
assert [item["kind"] for item in source] == ["unset", "integer", "real", "reference"]
assert source[1]["value"] == -7 and source[3]["value"] == 12
assert struct.pack(">d", source[2]["value"]) == bytes.fromhex("8000000000000000")
print("ordered aggregate scalar fixture and signed zero verified")
