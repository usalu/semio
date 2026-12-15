import json
import re
import sys
import tomllib


def installed(result):
    if result["exit"] != 0:
        return []
    return [line.strip() for line in re.split(r"\r\n|\n|\r", result["output"]) if line.strip()]


def runs(program, banner, result):
    if result["exit"] != 0:
        return False
    return any(re.match(re.escape(banner) + r"[0-9]", line) for line in re.split(r"\r\n|\n|\r", result["output"]))


def missing(spec, case):
    table = tomllib.loads(case["manifest"]).get("toolchain", {})
    targets = installed(case["results"]["targets"])
    components = set(installed(case["results"]["components"]))
    out = []
    for program in spec["programs"]:
        if not runs(program, spec["banner"].replace("{program}", program), case["results"]["programs"][program]):
            out.append("program:" + program)
    for name in table.get("components", []):
        names = [name] + ([spec["aliases"][name]] if name in spec["aliases"] else [])
        if not any(n in components or any(n + "-" + t in components for t in targets) for n in names):
            out.append("component:" + name)
    for name in table.get("targets", []):
        if name not in targets:
            out.append("target:" + name)
    return out


def main():
    fixture = json.load(sys.stdin)
    print(json.dumps([missing(fixture["spec"], case) for case in fixture["cases"]]))


main()
