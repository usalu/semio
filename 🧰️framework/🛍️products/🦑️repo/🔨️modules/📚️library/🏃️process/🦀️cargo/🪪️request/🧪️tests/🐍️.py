"""🐍 Independent oracle of the Cargo request keys: reads the schema flag sets and prints buildKey and requestKey of every fixture case (stdlib only). usage: python -I this.py schema.json cases.json"""
import hashlib, json, sys

schema = json.load(open(sys.argv[1], encoding="utf8"))["definitions"]
valued, bare, build, size = set(schema["Valued"]["enum"]), set(schema["Bare"]["enum"]), set(schema["Build"]["enum"]), schema["Key"]["maxLength"]
key = lambda value: hashlib.sha256(json.dumps(value, separators=(",", ":"), ensure_ascii=False).encode("utf8")).hexdigest()[:size]
out = []
for case in json.load(open(sys.argv[2], encoding="utf8"))["cases"]:
    args, rows, i = case["args"], [], 1
    while i < len(args) and args[i] != "--":
        flag, eq, value = args[i].partition("=")
        if args[i] in bare:
            rows.append([args[i], None])
        elif flag in valued:
            if not eq:
                i += 1
                value = args[i] if i < len(args) else None
            if value is not None:
                rows.append([flag, value])
        i += 1
    command = args[0] if args else "-"
    out.append({"buildKey": key([command, [r for r in rows if r[0] in build]]), "requestKey": key([command, rows])})
print(json.dumps(out))
