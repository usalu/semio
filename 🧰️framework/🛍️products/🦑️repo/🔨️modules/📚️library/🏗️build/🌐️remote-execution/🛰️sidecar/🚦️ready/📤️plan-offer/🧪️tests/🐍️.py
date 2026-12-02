import json,sys

BASIS=8500

def decide(row):
    limit=row["ceilingMegabytes"]*BASIS//10000
    args=row["arguments"]
    if row["kind"]!="repo" or not args or args[0]!="run-many":
        return {"action":"skip","reason":"not-plan","limitMegabytes":limit}
    peak=row["peakMegabytes"]
    if peak is None or not peak>0:
        return {"action":"skip","reason":"no-peak","limitMegabytes":limit}
    if peak>=limit:
        return {"action":"offer","limitMegabytes":limit}
    return {"action":"skip","reason":"within-bound","limitMegabytes":limit}

if __name__=="__main__":
    print(json.dumps([decide(row) for row in json.loads(sys.argv[2])]))
