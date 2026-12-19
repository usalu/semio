"""🛌️ Independent model of a deferred promotion: classifies a stage end with Python `re` and decides the retry and the persistence, over the vectors and the schema given as arguments.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import json,re,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))

def deferred(exit_code,lines):
    if exit_code!=POLICY["exit"]:
        return False
    return any(re.search(pattern,re.sub(r"\x1b\[[0-9;]*m","",line)) for line in lines for pattern in POLICY["patterns"])

def retry(at):
    return at+POLICY["retryMilliseconds"]

def persisting(since,now):
    return now-since>=POLICY["persistMilliseconds"]

print(json.dumps({
    "classify":[deferred(row["exit"],row["lines"]) for row in VECTORS["classify"]],
    "retry":[retry(row["at"]) for row in VECTORS["retry"]],
    "persist":[persisting(row["since"],row["now"]) for row in VECTORS["persist"]]
}))
