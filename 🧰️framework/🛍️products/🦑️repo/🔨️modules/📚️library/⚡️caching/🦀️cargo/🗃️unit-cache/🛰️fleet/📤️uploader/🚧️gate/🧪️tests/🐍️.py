import json,os,sys
here=os.path.dirname(os.path.abspath(__file__))
corpus=json.load(open(os.path.join(here,[n for n in os.listdir(here) if n.endswith(".json")][0]),encoding="utf8"))
pol=corpus["policy"]
def delay(reason,attempts):return min(pol["deniedMaximumBackoffMilliseconds"] if reason=="denied" else pol["maximumBackoffMilliseconds"],pol["retryBackoffMilliseconds"]*2**(attempts-1))
failures=0
for case in corpus["cases"]:
    gate={"signature":None,"reasons":{}}
    for step in case["steps"]:
        if gate["signature"]!=step["signature"]:gate={"signature":step["signature"],"reasons":{}}
        known=gate["reasons"].get(step["reason"])
        if known is None or known[1]<=step["now"]:
            attempts=(known[0] if known else 0)+1;gate["reasons"][step["reason"]]=(attempts,step["now"]+delay(step["reason"],attempts))
        got={"until":max(v[1] for v in gate["reasons"].values()),"attempts":gate["reasons"][step["reason"]][0]}
        if got!={"until":step["until"],"attempts":step["attempts"]}:failures+=1;print("MISMATCH",case["name"],step,got)
print("ok" if failures==0 else "failed");sys.exit(1 if failures else 0)
