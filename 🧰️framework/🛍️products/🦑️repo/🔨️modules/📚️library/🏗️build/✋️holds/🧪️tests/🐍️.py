"""✋️ Independent model of the declared holds: argv is the vectors, the hold schema, the reinstall policy and the data file; stdout the verdicts, the brakes, per hold the release list and verdicts of the delivered data, and the number of truncated copies of the delivered data that do not hold."""
import json
import re
import sys

ORIGIN = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,63}")
NAMES = ("self-reinstall", "fleet-host", "worker-status", "native")
REASONS = ("daemon-freeze", "grant")


def origin_ok(value):
    return isinstance(value, str) and ORIGIN.fullmatch(value) is not None


def hold_ok(hold):
    if not isinstance(hold, dict) or set(hold) != {"reason", "released"}:
        return False
    released = hold["released"]
    return hold["reason"] in REASONS and isinstance(released, list) and len(released) <= 512 and all(origin_ok(item) for item in released) and len(set(released)) == len(released)


def read_file(text, maximum):
    if text is None:
        return "missing", None
    if len(text.encode("utf-8")) > maximum:
        return "invalid", None
    try:
        value = json.loads(text)
    except ValueError:
        return "invalid", None
    if not isinstance(value, dict) or not {"version", "holds"} <= set(value) or not set(value) <= {"$schema", "version", "holds"}:
        return "invalid", None
    if value["version"] != 1 or isinstance(value["version"], bool) or not isinstance(value["holds"], dict):
        return "invalid", None
    if "$schema" in value and not isinstance(value["$schema"], str):
        return "invalid", None
    if any(name not in NAMES or not hold_ok(hold) for name, hold in value["holds"].items()):
        return "invalid", None
    return "ok", value["holds"]


def read_machine(text, field):
    if text is None:
        return "absent", None
    try:
        value = json.loads(text)
    except ValueError:
        return "invalid", None
    origin = value.get(field) if isinstance(value, dict) else None
    return ("origin", origin) if origin_ok(origin) else ("invalid", None)


def decide(name, explicit, machine, holds_file):
    if explicit:
        return {"held": False, "code": "explicit"}
    if machine[0] == "absent":
        return {"held": False, "code": "not-fleet"}
    if holds_file[0] == "missing":
        return {"held": True, "code": "file-missing"}
    if holds_file[0] == "invalid":
        return {"held": True, "code": "file-invalid"}
    hold = holds_file[1].get(name)
    if hold is None:
        return {"held": False, "code": "not-declared"}
    if machine[0] == "invalid":
        return {"held": True, "code": "origin-unknown"}
    return {"held": False, "code": "released"} if machine[1] in hold["released"] else {"held": True, "code": "held"}


def brake(held, environment, variable, value, marker):
    result = dict(environment)
    marked = marker in result
    if held:
        if result.get(variable) == value and not marked:
            return result
        result[variable] = value
        result[marker] = "self-reinstall"
        return result
    if marked:
        result.pop(variable, None)
        result.pop(marker, None)
    return result


def owned(environment, variable, marker):
    return [variable, marker] if marker in environment else []


def refused(rows, machine, holds_file):
    return {install: next(name for name in row["holds"] if decide(name, False, machine, holds_file)["held"]) for install, row in rows.items() if any(decide(name, False, machine, holds_file)["held"] for name in row["holds"])}


def refusal_of(output, prefix):
    for line in output.splitlines():
        found = re.search(re.escape(prefix) + r" (\S+) ([a-z-]+): ", line)
        if found:
            return {"install": found.group(1), "hold": found.group(2)}
    return None


def main():
    paths = sys.argv[1:5]
    vectors, schema, policy = [json.load(open(path, encoding="utf-8")) for path in paths[:3]]
    raw = open(paths[3], "rb").read()
    data = raw.decode("utf-8")
    protocol = schema["definitions"]["Protocol"]["const"]
    text = lambda table, key: None if key is None else vectors[table][key]
    verdicts = [decide(row["hold"], row["explicit"], read_machine(text("machines", row["machine"]), protocol["originField"]), read_file(text("files", row["file"]), protocol["maximumBytes"])) for row in vectors["verdicts"]]
    brakes = [brake(row["held"], row["environment"], policy["optOut"], policy["optOutValue"], protocol["brakeMarker"]) for row in vectors["brakes"]]
    owners = [owned(row["expected"], policy["optOut"], protocol["brakeMarker"]) for row in vectors["brakes"]]
    delivered = read_file(data, protocol["maximumBytes"])
    summary = {name: {"released": delivered[1][name]["released"], "fleet": decide(name, False, ("origin", "g1-m05"), delivered), "devCheckout": decide(name, False, ("absent", None), delivered)} for name in delivered[1]}
    cuts = [read_file(raw[:length].decode("utf-8", "replace"), protocol["maximumBytes"]) for length in range(len(raw.rstrip()))]
    free = sum(1 for cut in cuts for name in NAMES if not decide(name, False, ("origin", "g1-m05"), cut)["held"])
    installers = schema["definitions"]["Installers"]["const"]
    refusals = [refused(installers["installers"], read_machine(text("machines", row["machine"]), protocol["originField"]), read_file(row["holds"], protocol["maximumBytes"])) for row in vectors["installers"]]
    outputs = [refusal_of(row["output"], installers["prefix"]) for row in vectors["outputs"]]
    print(json.dumps({"refusals": refusals, "outputs": outputs, "verdicts": verdicts, "brakes": brakes, "owned": owners, "delivered": summary, "truncatedFree": free}, sort_keys=True))


main()
