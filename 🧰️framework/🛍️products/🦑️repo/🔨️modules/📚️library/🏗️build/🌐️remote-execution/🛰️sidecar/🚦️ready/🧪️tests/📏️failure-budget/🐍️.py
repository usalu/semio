"""📏️ Independent model of the failure-log budget: the output lines `line 0` … of each vector and its closing lines `closing 0` …, cut to `mirrorLines` by keeping the head and the tail around one counted left-out line, printed as one list of lines per vector.
Usage: 🐍️.py <readiness schema> <vectors>
@see ../../🧬️schema/🔣️.json `Policy.mirrorLines`
@see ./🧪️vectors.json
"""
import json,sys
budget=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]["mirrorLines"]
def log(count,closing):
    lines=["line %d"%index for index in range(count)];ends=["closing %d"%index for index in range(closing)];room=budget-closing
    if count<=room:return lines+ends
    keep=room-1;head=(keep+1)//2;tail=keep-head;left=count-keep
    return lines[:head]+["[...] %d lines left out / %d Zeilen ausgelassen"%(left,left)]+lines[count-tail:]+ends
print(json.dumps([log(row["lines"],row["closing"]) for row in json.load(open(sys.argv[2],encoding="utf-8"))["cases"]]))
