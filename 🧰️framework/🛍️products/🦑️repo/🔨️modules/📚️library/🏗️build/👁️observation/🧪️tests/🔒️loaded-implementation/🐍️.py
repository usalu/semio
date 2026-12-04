import hashlib,json,sys

def digest(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()

def main(path):
    table=json.load(open(path,encoding="utf-8"))
    loaded,edited=digest(table["loaded"]),digest(table["edited"])
    rows={}
    for scenario in table["scenarios"]:
        finishes=scenario["pinned"] or scenario["declared"]
        current=edited if scenario["edit"] else loaded
        recorded=loaded if scenario["edit"] and finishes else current
        rows[scenario["id"]]={
            "recorded":recorded,
            "holdsLoadedRow":True if not scenario["edit"] else scenario["pinned"],
            "holdsCurrentRow":True if not scenario["edit"] else not scenario["pinned"],
        }
    print(json.dumps({"loaded":loaded,"edited":edited,"rows":rows}))

main(sys.argv[1])
