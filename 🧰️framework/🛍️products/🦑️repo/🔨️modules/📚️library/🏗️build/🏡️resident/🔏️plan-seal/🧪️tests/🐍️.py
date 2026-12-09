"""🔏️ Independent oracle of the plan seal rules: recomputes the canonical arguments and the seal keys of `🔣️.json` from the declared policy (the presentation options of the schema), and `check` fails when the fixture and the oracle disagree."""
import hashlib, json, pathlib, sys

SCHEMA = json.loads((pathlib.Path(__file__).resolve().parent.parent / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))
POLICY = SCHEMA["definitions"]["Policy"]["const"]
KEY = SCHEMA["definitions"]["Key"]["const"]
MODES = {option["name"]: option["value"] for option in POLICY["presentationOptions"]}


def canonical(arguments):
    kept, at = [], 0
    while at < len(arguments):
        argument = arguments[at]
        if argument == "--":
            kept.extend(arguments[at:])
            break
        name = argument.split("=", 1)[0]
        mode = MODES.get(name)
        if mode is None:
            kept.append(argument)
        elif mode == "separate" and "=" not in argument:
            at += 1
        at += 1
    return kept


def key(fields):
    values = dict(fields, version=POLICY["version"], targets=sorted(set(fields["targets"])), arguments=canonical(fields.get("arguments", [])))
    text = json.dumps([values.get(name) for name in KEY], separators=(",", ":"), ensure_ascii=False)
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def compute(fixture):
    return {
        "arguments": [dict(case, expect=canonical(case["input"])) for case in fixture["arguments"]],
        "keys": [dict(case, expect=key(case["fields"])) for case in fixture["keys"]],
    }


if __name__ == "__main__":
    path = pathlib.Path(sys.argv[2])
    fixture = json.loads(path.read_text(encoding="utf-8"))
    expected = compute(fixture)
    if sys.argv[1] == "write":
        path.write_text(json.dumps(expected, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    elif sys.argv[1] == "check":
        if expected != fixture:
            sys.exit("fixture and oracle disagree")
