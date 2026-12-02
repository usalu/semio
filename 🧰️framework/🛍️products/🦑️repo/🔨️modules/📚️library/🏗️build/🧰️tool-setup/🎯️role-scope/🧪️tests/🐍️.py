import json, sys

request = json.load(sys.stdin)
table = json.load(open(request["table"], encoding="utf-8"))
policy = json.load(open(request["policy"], encoding="utf-8"))["definitions"]["Policy"]["const"]
platforms = {row["id"]: row.get("platforms") for row in table["tools"]}


def available(tool, platform):
    return platforms[tool] is None or platform in platforms[tool]


def selected(role, platform):
    wanted = {tool for group in policy["roles"][role] for tool in policy["groups"][group]}
    return [tool for tool in table["groups"]["all"] if tool in wanted and available(tool, platform)]


def parse(args):
    if args[:3] != ["tools", "setup", "all"] or len(args) > 4 or len(args) == 4 and args[3] not in policy["roles"]:
        return "refused"
    return args[3] if len(args) == 4 else None


json.dump({
    "roles": [selected(row["role"], row["platform"]) for row in request["roles"]],
    "outside": [[tool for tool in table["groups"]["all"] if tool not in selected(row["role"], row["platform"]) and available(tool, row["platform"])] for row in request["outside"]],
    "arguments": [parse(row["args"]) for row in request["arguments"]],
    "groupCount": {tool: sum(tool in members for members in policy["groups"].values()) for tool in table["groups"]["all"]},
}, sys.stdout)
