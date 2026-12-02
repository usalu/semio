import json, sys

def refusal(case):
    if not case["absolute"]: return "relative"
    if ".git" in case["markers"] or ".cargo/config.toml" in case["markers"]: return "checkout"
    return None

print(json.dumps([refusal(case) for case in json.load(sys.stdin)["cases"]]))
