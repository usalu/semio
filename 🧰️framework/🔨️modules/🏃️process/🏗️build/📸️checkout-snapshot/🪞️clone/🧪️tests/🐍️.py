import json,sys
"""Independent recomputation of the physical copy decision and of the probe verdict of `checkout-clone-v1`: a base that clones is never refused, a base that cannot clone refuses once copied plus next bytes exceed the budget; a probe answers `other-device` when the devices differ, else `cloned` or `unsupported`. Reads the fixture from argv[1], prints one JSON object with `decisions` and `probes`."""
def allowed(row,budget):
    return row["clone"] or row["copied"]+row["next"]<=budget
def verdict(row):
    first,second=row["devices"]
    if first!=second:return {"clone":False,"reason":"other-device"}
    return {"clone":True,"reason":"cloned"} if row["clones"] else {"clone":False,"reason":"unsupported"}
fixture=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps({"decisions":[allowed(row,fixture["budget"]) for row in fixture["decisions"]],"probes":[verdict(row) for row in fixture["probes"]]}))
