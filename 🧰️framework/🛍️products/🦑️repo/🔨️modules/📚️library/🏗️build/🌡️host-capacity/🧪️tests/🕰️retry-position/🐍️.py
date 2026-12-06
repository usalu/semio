"""Independent reading of `--queued-since` written from the documented rule (a non-negative integer of epoch milliseconds not after now), with the standard library only."""
import json, re, sys

fixture = json.load(open(sys.argv[1], encoding="utf8"))
now = fixture["now"]
out = []
for row in fixture["rows"]:
    head, value = row["head"], None
    for index, argument in enumerate(head):
        if argument == "--queued-since":
            value = head[index + 1]
        elif argument.startswith("--queued-since="):
            value = argument.split("=", 1)[1]
    if value is None:
        out.append(None)
    elif re.fullmatch(r"[0-9]+", value) and int(value) <= now:
        out.append(int(value))
    else:
        out.append("refused")
print(json.dumps(out))
