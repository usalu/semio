import json, struct, sys
from pathlib import Path
out=Path(sys.argv[1]).read_bytes()
fields=[b"doc-\xce\xb1",b"link",bytes([0,255,1]),bytes([5,7])]
expected=b"SQO1"+struct.pack(">4I",*(len(x) for x in fields))+b"".join(fields)
assert out == expected
caps=json.loads(Path(sys.argv[2]).read_text())
for axis in ("maximumItems","maximumCopyBytes","maximumCapacityBytes","maximumReleaseBytes"):
 assert caps["operation"][axis] > sum(caps[k]["retained"][axis] for k in ("cleanup","transit","infrastructure")),axis
assert caps["operationFuel"] > sum(caps[k]["workFuel"] for k in ("cleanup","transit","infrastructure"))
assert caps["operationExecutionFuel"] > caps["cleanup"]["executionFuel"]
assert caps["cleanup"]["maximumMicroseconds"] > caps["infrastructure"]["maximumCleanupMicroseconds"]
assert caps["infrastructure"]["retained"]["maximumCapacityBytes"] > 64*1024*1024
assert caps["drive"]["maximumCapacityBytes"] > 64*1024*1024
print("independent Python struct oracle and static caps arithmetic passed")
