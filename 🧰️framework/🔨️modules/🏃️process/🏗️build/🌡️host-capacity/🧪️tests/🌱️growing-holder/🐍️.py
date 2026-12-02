"""🌱️ Independent model of the rule that a holder gets no further graph plan while one of its plans holds 90 percent or more of its reservation."""
import json,os
fixture=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🧫️fixtures","🔣️.json"),encoding="utf8"))
def verdict(case):
    held=case["held"]
    growing=held["pid"]==case["holder"] and held["observed"]*10000>=held["reserved"]*9000
    return "wait" if growing else "admit"
print(json.dumps({c["name"]:verdict(c) for c in fixture["cases"]}))
