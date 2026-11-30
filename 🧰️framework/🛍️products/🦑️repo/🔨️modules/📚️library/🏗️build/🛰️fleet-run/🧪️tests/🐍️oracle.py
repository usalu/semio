import json
import sys


def decide(policy, request):
    if request["local"]:
        return {"where": "local", "reason": "forced", "detail": "--local"}
    mode = policy["mode"]
    if request.get("mode") == mode["disabled"]:
        return {"where": "local", "reason": "disabled", "detail": mode["variable"] + "=" + mode["disabled"]}
    refused = policy["commands"][request["command"]]["localOptions"]
    for flag in request["flags"]:
        if flag in refused:
            return {"where": "local", "reason": "options", "detail": flag}
    return {"where": "fleet", "reason": "auto", "detail": ""}


if __name__ == "__main__":
    policy = json.load(open(sys.argv[1], encoding="utf-8"))
    requests = json.load(sys.stdin)
    json.dump([decide(policy, request) for request in requests], sys.stdout)
