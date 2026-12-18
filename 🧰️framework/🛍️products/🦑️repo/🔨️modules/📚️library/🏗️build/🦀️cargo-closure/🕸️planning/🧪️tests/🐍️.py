import json, sys

PLANNED = {"build", "b", "check", "c", "clippy", "doc", "d", "run", "r", "rustc", "test", "t", "bench"}


def swap(args, target):
    command = args[0] if args else ""
    if command not in PLANNED and command != "metadata":
        return None
    head = args.index("--") if "--" in args else len(args)
    if command == "metadata" and "--no-deps" in args[:head]:
        return None
    result = list(args)
    for index in range(1, head):
        if result[index] == "--manifest-path":
            if index + 1 >= head:
                return None
            result[index + 1] = target
            return result
        if result[index].startswith("--manifest-path="):
            result[index] = "--manifest-path=" + target
            return result
    return [result[0], "--manifest-path", target] + result[1:]


json.dump([swap(row["args"], row["target"]) for row in json.load(sys.stdin)], sys.stdout)
