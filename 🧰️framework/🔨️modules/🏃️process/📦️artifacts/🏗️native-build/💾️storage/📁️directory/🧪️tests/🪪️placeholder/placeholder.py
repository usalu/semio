import json, sys

S_IFMT = 0o170000

def holds(row, held, home):
    if (row["dev"], row["ino"], row["mode"]) == (held["dev"], held["ino"], held["mode"]):
        return True
    return row["ino"] == held["ino"] and row["dev"] == home and (row["mode"] & S_IFMT) == (held["mode"] & S_IFMT)

if __name__ == "__main__":
    print(json.dumps([holds(v["row"], v["held"], v["home"]) for v in json.load(open(sys.argv[1], encoding="utf8"))]))
