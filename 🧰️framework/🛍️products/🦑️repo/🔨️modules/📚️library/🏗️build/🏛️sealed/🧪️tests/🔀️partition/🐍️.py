"""🐍️ Independent oracle of `sealedTreesIncoherenceV1`: the first path on which a door capture and a kernel capture disagree (a file both hold with other content, or a path one holds and the other found absent), else null. Prints the fixture with every case's `path` recomputed. @see ./🟦️.ts"""
import json,sys
def first(door,kernel,door_absent,kernel_absent):
    for path in kernel:
        if path in door and door[path]!=kernel[path]:return path
    for path in door_absent:
        if path in kernel:return path
    for path in kernel_absent:
        if path in door:return path
    return None
data=json.load(open(sys.argv[1]))
for case in data["cases"]:
    case["path"]=first(case["door"],case["kernel"],case.get("doorAbsent",[]),case.get("kernelAbsent",[]))
    case["coherent"]=case["path"] is None
print(json.dumps(data,separators=(",",":"),ensure_ascii=False))
