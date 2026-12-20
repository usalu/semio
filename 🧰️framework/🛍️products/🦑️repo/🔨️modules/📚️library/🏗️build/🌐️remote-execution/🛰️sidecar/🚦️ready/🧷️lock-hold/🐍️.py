"""🧷️ Independent model of the lock hold: the bounded hold, the digest a dependency stage counts for and the transition of a look, over the vectors and the schema given as arguments.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import json,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))

def hold(coherent,now,since):
    if coherent:
        return {"since":None,"hold":False}
    start=now if since is None else since
    return {"since":start,"hold":now-start<POLICY["holdMaximumMilliseconds"]}

def digest(held,live,passed):
    return passed if held and passed is not None else live

def transition(before,after):
    if before["since"] is None and after["since"] is not None and after["hold"]:
        return "held"
    if before["since"] is not None and after["since"] is None:
        return "released"
    if before["hold"] and not after["hold"]:
        return "expired"
    return None

print(json.dumps({
    "hold":[hold(row["coherent"],row["now"],row["since"]) for row in VECTORS["hold"]],
    "digest":[digest(row["hold"],row["live"],row["passed"]) for row in VECTORS["digest"]],
    "transition":[transition(row["before"],row["after"]) for row in VECTORS["transition"]]
}))
