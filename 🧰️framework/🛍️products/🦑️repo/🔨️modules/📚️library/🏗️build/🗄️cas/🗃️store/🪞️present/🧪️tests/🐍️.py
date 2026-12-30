import json,sys

def decide(case):
    named=set(case["names"])
    skips=case["held"]=="whole" and {"hash","size"}<=named
    refusal={"same":None,"other":"digest-mismatch","short":"length-mismatch","broken":"aborted"}[case["offered"]]
    return {"id":case["id"],"outcome":refusal or ("exists" if case["held"]=="whole" else "created"),"written":not skips}

json.dump([decide(case) for case in json.load(sys.stdin)["cases"]],sys.stdout)
