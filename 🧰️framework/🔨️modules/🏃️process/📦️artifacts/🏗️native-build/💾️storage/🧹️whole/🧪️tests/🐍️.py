import json,sys

fixture=json.load(open(sys.argv[1],encoding="utf-8"))["payloadRoots"]
volume=fixture["volume"]
journal=fixture["journal"]

def payload_root(backend,path):
    if backend=="mounted-image":
        return False
    parts=path.split("/")
    return len(parts)==2 and parts[0]==volume and parts[1]!=journal

print(json.dumps([payload_root(case["backend"],case["path"]) for case in fixture["cases"]]))
