import json, os, sys

def gone(record, root):
    if record is None:
        return False
    try:
        info = os.stat(root)
    except OSError:
        return True
    return info.st_ino != record["ino"]

def main():
    cases = json.load(sys.stdin)
    out = []
    for case in cases:
        record = None if case["ino"] is None else {"ino": case["ino"]}
        out.append(gone(record, case["root"]))
    json.dump(out, sys.stdout)

main()
