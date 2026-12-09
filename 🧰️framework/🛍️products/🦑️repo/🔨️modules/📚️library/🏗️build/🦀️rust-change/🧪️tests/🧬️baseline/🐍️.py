import json
import sys

"""Independent recomputation of the regression-aware verdict of the Rust gate: a failing crate is pre-existing only when the live baseline fails it with the same code, the same file and the same first line of the message (one a prefix of the other after cutting), and the change touches neither the crate nor the directory of the failing file; everything else is a regression, and only regressions fail the landing."""
document = json.load(open(sys.argv[1]))
limit = document["diagnosticCharacters"]


def line(error):
    return error["message"].split("\n")[0].strip()[:limit]


def same(before, after):
    one, two = line(before), line(after)
    return before["code"] == after["code"] and before["file"] == after["file"] and (one.startswith(two) or two.startswith(one))


def classify(case):
    out = {}
    for crate, error in case["failing"].items():
        old = case["baseline"].get(crate)
        inside = any(error["file"].startswith(directory + "/") for directory in case["touchedDirectories"])
        out[crate] = "preexisting" if old is not None and crate not in case["touched"] and same(old, error) and not inside else "regression"
    status = "failed" if "regression" in out.values() else "passed"
    return {"classes": out, "status": status}


print(json.dumps({case["id"]: classify(case) for case in document["cases"]}))
