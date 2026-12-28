"""🥇️ Independent model of the kept failure: ranks both candidates and names the one that stays.
Usage: 🐍️.py <vectors>
@see ./🧪️vectors.json
"""
import json,sys
VECTORS=json.load(open(sys.argv[1],encoding="utf-8"))

def kept(row):
    previous,upcoming=row["previous"],row["next"]
    if previous is None or not row["applies"] or (upcoming is not None and upcoming["stage"]==previous["stage"]):
        return "next"
    if upcoming is None:
        return "previous"
    rank=lambda failure:(failure["code"] not in VECTORS["degradingCodes"],VECTORS["order"].index(failure["stage"]))
    return min((("previous",previous),("next",upcoming)),key=lambda pair:rank(pair[1]))[0]

print(json.dumps([kept(row) for row in VECTORS["cases"]]))
