import json
import sys


def admission(table, args):
    for row in table["rows"]:
        if row["command"] != (args[0] if args else None):
            continue
        subcommands = row.get("subcommands")
        if subcommands is not None and (args[1] if len(args) > 1 else "") not in subcommands:
            continue
        return {"operation": row["operation"], "disk": row["disk"]}
    return None


def main():
    request = json.load(sys.stdin)
    print(json.dumps([admission(request["table"], row) for row in request["rows"]]))


if __name__ == "__main__":
    main()
