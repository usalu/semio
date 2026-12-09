import json
import sys


def resident(table, args):
    head = args[: args.index("--")] if "--" in args else args
    for row in table["rows"]:
        segments = row["segments"]
        if head[: len(segments)] == segments and ("flag" not in row or row["flag"] in head):
            return True
    return False


def service(table, args):
    head = args[: args.index("--")] if "--" in args else args
    for row in table["rows"]:
        segments = row["segments"]
        if "serviceMegabytes" in row and head[: len(segments)] == segments and ("flag" not in row or row["flag"] in head):
            return row["serviceMegabytes"]
    return None


def main():
    request = json.load(sys.stdin)
    if request.get("service"):
        print(json.dumps([service(request["table"], row) for row in request["rows"]]))
        return
    print(json.dumps([resident(request["table"], row) for row in request["rows"]]))


if __name__ == "__main__":
    main()
