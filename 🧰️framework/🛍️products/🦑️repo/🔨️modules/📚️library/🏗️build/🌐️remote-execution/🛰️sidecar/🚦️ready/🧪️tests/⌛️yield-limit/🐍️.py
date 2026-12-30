"""⌛️ The independent reading of the bounded yield: arguments are the readiness schema and the vectors, the output is whether each case still yields."""
import json,sys
definitions=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]
policy,before=definitions["Policy"]["const"],definitions["DegradedPolicy"]["const"]["attemptsBeforeDegraded"]
def yields(case):
 record=case["record"]
 if not record or not record["capabilitiesWithheld"] or record["nextAttemptMs"] is None: return True
 limit=policy["degradedYieldMaximumMilliseconds"]
 for _ in range(0 if case["changed"] else record["attempts"]-before):
  limit=min(limit*2,policy["degradedYieldCeilingMilliseconds"])
 return case["overdueMilliseconds"]<limit
print(json.dumps([yields(case) for case in json.load(open(sys.argv[2],encoding="utf-8"))["cases"]]))
