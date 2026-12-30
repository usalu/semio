"""🧯️ Independent oracle of the brake of `repo land` and `repo stage`: exits non-zero naming every case that differs from the fixture."""
import json, os, sys

OPT, MARK = "SEMIO_REPO_SELF_REINSTALL", "SEMIO_REPO_SELF_REINSTALL_HELD"


def held(case, name):
    """A fleet machine holds a name while the file is missing, or declares it without releasing this origin."""
    if case["machine"] is None:
        return False
    if case["holds"] is None:
        return True
    hold = case["holds"]["holds"].get(name)
    return hold is not None and case["machine"]["originId"] not in hold["released"]


def brake(case):
    environment = dict(case["environment"])
    marked = MARK in environment
    if held(case, "self-reinstall") or held(case, "native"):
        if not (environment.get(OPT) == "off" and not marked):
            environment[OPT], environment[MARK] = "off", "self-reinstall"
    elif marked:
        environment.pop(OPT, None)
        environment.pop(MARK)
    return environment


table = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))
wrong = [case["name"] for case in table["cases"] if brake(case) != case["expected"]]
if wrong:
    sys.exit("differs: " + ", ".join(wrong))
print(len(table["cases"]))
