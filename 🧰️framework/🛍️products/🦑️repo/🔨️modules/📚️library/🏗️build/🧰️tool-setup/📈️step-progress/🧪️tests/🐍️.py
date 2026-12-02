import json, re, sys

request = json.load(sys.stdin)
policy = json.load(open(request["policy"], encoding="utf-8"))["definitions"]
rule, texts = policy["Policy"]["const"], policy["Texts"]["const"]
patterns = request["patterns"]


def megabytes(value):
    return value // 1048576


def detail(language, progress):
    if "received" not in progress:
        return texts["none"][language]
    if progress.get("total", 0) > 0:
        return texts["bytesOf"][language].replace("{megabytes}", str(megabytes(progress["received"]))).replace("{total}", str(megabytes(progress["total"])))
    return texts["bytes"][language].replace("{megabytes}", str(megabytes(progress["received"])))


def line(language, row):
    step = rule["steps"][row["step"]]
    values = {"prefix": rule["prefix"], "tool": row["tool"], "step": step["en"] + " / " + step["de"], "detail": detail(language, row["progress"]), "quiet": str(row["quiet"]), "bound": str(row["bound"])}
    out = texts["waiting"][language]
    for key, value in values.items():
        out = out.replace("{" + key + "}", value)
    return out


def parse(text):
    for expression in patterns:
        found = re.match(expression.replace("(?<", "(?P<"), text)
        if found:
            return {"step": found.group("step"), "done": int(found.group("done")), "bound": int(found.group("bound"))}
    return None


answer = {
    "stalled": [row["quiet"] >= rule["steps"][row["step"]]["stallSeconds"] for row in request["stalled"]],
    "attempts": [rule["attempts"].get(row["kind"], 1) for row in request["attempts"]],
    "lines": [{language: line(language, row) for language in ("en", "de")} for row in request["lines"]],
    "parsed": [{language: parse(line(language, row)) for language in ("en", "de")} for row in request["lines"]],
}
json.dump(answer, sys.stdout)
