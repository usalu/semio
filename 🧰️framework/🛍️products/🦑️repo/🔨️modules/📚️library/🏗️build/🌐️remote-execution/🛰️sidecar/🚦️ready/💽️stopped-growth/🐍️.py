"""💽️ Independent model of the need a stopped stage teaches: reads the policy and the vectors given as arguments and prints one number or null per case as JSON.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import json,math,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))

def need(case):
    own=[run for run in case["runs"] if run["stage"]==case["stage"]]
    passed=[index for index,run in enumerate(own) if run["outcome"]=="ok"]
    since=own[passed[-1]+1:] if passed else own
    grown=[run.get("growthMegabytes") or 0 for run in since if (run["outcome"],(run.get("stopBy") or {}).get("reason"))==(POLICY["outcome"],POLICY["reason"])]
    return math.ceil(max(max(grown)*VECTORS["factor"],max(grown)+case["floor"])) if any(grown) else None

print(json.dumps([need(case) for case in VECTORS["cases"]]))
