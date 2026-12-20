import json,sys

def expand(text,fixture):
    return text.replace("{mapping}",fixture["mapping"]).replace("{image}",fixture["image"])

def classify(policy,resource):
    best=None
    for row in policy["classes"]:
        for match in row["match"]:
            value=match["value"]
            if match["kind"]=="exact" and resource==value:
                return row
            if match["kind"]=="prefix" and resource.startswith(value) and (best is None or len(value)>best[0]):
                best=(len(value),row)
    return best[1] if best else None

def out_of_order(policy,held,requested):
    wanted=classify(policy,requested)
    if wanted is None or wanted["rank"]==0 or wanted.get("inert"):
        return False
    edges={(edge["from"],edge["to"]) for edge in policy["allowed"] if "binding" not in edge}
    for resource in held:
        row=classify(policy,resource)
        if row is None or row.get("inert"):
            continue
        if row["rank"]>wanted["rank"] and (row["id"],wanted["id"]) not in edges:
            return True
    return False

def main():
    request=json.load(sys.stdin)
    fixture=request["fixture"]
    policy=request["policy"]
    answers={}
    for case in fixture["cases"]:
        answers[case["name"]]=out_of_order(policy,[expand(item,fixture) for item in case["held"]],expand(case["requested"],fixture))
    json.dump(answers,sys.stdout)

main()
