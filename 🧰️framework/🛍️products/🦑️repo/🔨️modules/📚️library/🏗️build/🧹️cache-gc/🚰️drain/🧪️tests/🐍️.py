"""🐍️ Independent oracle for the plan of the image drain: the images born with a drain bound above zero, in the order of the rule."""
import json,sys
order=["graph","rust","products","dependencies"]
cases=json.load(sys.stdin)
print(json.dumps([[{"partition":p,"waitMilliseconds":i["drainMilliseconds"]} for p in order for i in c["images"] if i["partition"]==p and i["born"] and i["drainMilliseconds"]>0] for c in cases]))
