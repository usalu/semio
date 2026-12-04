import json
import sys


def resident(table, args):
    head = args[: args.index("--")] if "--" in args else args
    for row in table["rows"]:
        segments = row["segments"]
        if head[: len(segments)] == segments and ("flag" not in row or row["flag"] in head):
            return True
    return False


def main():
    request = json.load(sys.stdin)
    print(json.dumps([resident(request["table"], row) for row in request["rows"]]))


if __name__ == "__main__":
    main()
