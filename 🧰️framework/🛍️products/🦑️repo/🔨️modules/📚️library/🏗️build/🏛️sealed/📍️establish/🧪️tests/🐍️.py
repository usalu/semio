import json, sys, pathlib

def route(environment, ports):
    if environment["token"] and ports["read"]:
        return {"route": "inherited", "lease": False}
    if environment["digest"] and ports["repin"]:
        return {"route": "restored", "lease": True}
    if environment["token"]:
        return {"refusal": "pinLost"}
    if environment["digest"]:
        return {"refusal": "pinAbsent"}
    if ports["establish"]:
        return {"route": "established", "lease": True}
    return {"refusal": "pinAbsent"}

cases = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text())["cases"]
bad = [case["name"] for case in cases if route(case["environment"], case["ports"]) != case["expected"]]
if bad:
    print("disagree:", bad)
    sys.exit(1)
print(f"{len(cases)} cases agree")
