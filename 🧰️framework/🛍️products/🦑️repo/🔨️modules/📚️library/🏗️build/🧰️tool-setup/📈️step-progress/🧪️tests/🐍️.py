import json, re, sys

request = json.load(sys.stdin)
policy = json.load(open(request["policy"], encoding="utf-8"))["definitions"]
rule, texts = policy["Policy"]["const"], policy["Texts"]["const"]
patterns = request["patterns"]


def megabytes(value):
    return value // 1048576


def detail(language, progress):
    if "received" not in progress:
        if "units" not in progress:
            return texts["none"][language]
        key = "unitsOf" if progress.get("unitsTotal", 0) >= progress["units"] else "units"
        return texts[key][language].replace("{count}", str(progress["units"])).replace("{total}", str(progress.get("unitsTotal", "")))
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


def dependency_activity(rows):
    with open(request["sdkSource"], encoding="utf-8") as source:
        sdk = json.load(source)["definitions"]["Policy"]["const"]
    counters = rule["dependencyActivity"] + [
        {"prefix": sdk[key], "mode": "shared", "maximum": sdk["maximumEntries"]}
        for key in ("captureProgressPrefix", "verifyProgressPrefix")
    ]
    with open(request["dependencyInstall"], encoding="utf-8") as source:
        installation = json.load(source)["$defs"]
    retirement = installation["SelectedRetirementProgress"]["const"]
    retirement_limit = installation["InstalledPathProtocol"]["const"]["maximumWork"]
    seen = {}
    result = []
    binding_total = None
    binding_canonical = binding_changed = 0
    for row in rows:
        matched = False
        binding = rule["bindingActivity"]
        if row["resource"].startswith(binding["prefix"]):
            raw = row["resource"][len(binding["prefix"]):]
            match = re.fullmatch(binding["pattern"], raw)
            if row.get("mode", "shared") == binding["mode"] and match:
                value, total, canonical, changed = map(int, match.groups())
                if total <= binding["maximum"] and value <= total and canonical + changed == value and canonical >= binding_canonical and changed >= binding_changed and value > seen.get(binding["prefix"], 0) and (binding_total is None or binding_total == total):
                    seen[binding["prefix"]] = value
                    binding_total = total
                    binding_canonical, binding_changed = canonical, changed
                    matched = True
            result.append(matched)
            continue
        if row["resource"].startswith(retirement["prefix"]):
            suffix = row["resource"][len(retirement["prefix"]):]
            match = re.fullmatch(retirement["pattern"], suffix)
            if row.get("mode", "shared") == retirement["mode"] and match:
                key = retirement["prefix"] + match.group(1)
                count = int(match.group(2))
                if seen.get(key, 0) < count <= retirement_limit:
                    seen[key] = count
                    matched = True
            result.append(matched)
            continue
        for spec in counters:
            if row.get("mode", "shared") != spec["mode"] or not row["resource"].startswith(spec["prefix"]):
                continue
            suffix = row["resource"][len(spec["prefix"]):]
            found = re.fullmatch(r"(0|[1-9][0-9]*)(?:/[1-9][0-9]*)?", suffix)
            if not found:
                break
            count = int(found.group(1))
            if count <= spec["maximum"] and count > seen.get(spec["prefix"], 0):
                seen[spec["prefix"]] = count
                matched = True
            break
        result.append(matched)
    return result


answer = {
    "dependencyActivity": dependency_activity(request["dependencyActivity"]),
    "stalled": [row["quiet"] >= rule["steps"][row["step"]]["stallSeconds"] for row in request["stalled"]],
    "attempts": [rule["attempts"].get(row["kind"], 1) for row in request["attempts"]],
    "lines": [{language: line(language, row) for language in ("en", "de")} for row in request["lines"]],
    "parsed": [{language: parse(line(language, row)) for language in ("en", "de")} for row in request["lines"]],
}
json.dump(answer, sys.stdout)
