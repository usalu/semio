"""🐍️ Independent oracle for the attach settle: reads the inventory of every case with the standard plist parser and decides whether a mounted image is listed exactly once with its mount point, the fact an attach that returned guarantees."""
import json,plistlib,sys
def verdict(corpus,case):
    images=plistlib.loads(case["inventory"].encode())["images"]
    rows=[row for row in images if row["image-path"]==corpus["image"]]
    if not case["mounted"]:
        return ["settled",len(rows)]
    rooted=len(rows)==1 and any(entity.get("mount-point")==corpus["root"] for entity in rows[0]["system-entities"])
    return ["settled" if rooted else "torn",len(rows)]
corpus=json.load(open(sys.argv[1]))
print(json.dumps([verdict(corpus,case) for case in corpus["cases"]]))
