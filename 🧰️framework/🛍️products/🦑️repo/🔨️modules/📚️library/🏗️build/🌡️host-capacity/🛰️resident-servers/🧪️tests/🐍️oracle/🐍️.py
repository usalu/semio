import json
import sys


def resident(table, args):
    head = args[: args.index("--")] if "--" in args else args
    for row in table["rows"]:
        segments = row["segments"]
        if head[: len(segments)] == segments and ("flag" not in row or row["flag"] in head):
            return True
    return False


def booked(table, args, field):
    head = args[: args.index("--")] if "--" in args else args
    for row in table["rows"]:
        segments = row["segments"]
        if field in row and head[: len(segments)] == segments and ("flag" not in row or row["flag"] in head):
            return row[field]
    return None


def main():
    request = json.load(sys.stdin)
    if request.get("service"):
        print(json.dumps([booked(request["table"], row, "serviceMegabytes") for row in request["rows"]]))
        return
    if request.get("grant"):
        print(json.dumps([booked(request["table"], row, "grantMegabytes") for row in request["rows"]]))
        return
    print(json.dumps([resident(request["table"], row) for row in request["rows"]]))


if __name__ == "__main__":
    main()
