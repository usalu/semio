"""🚫️ An independent model of the exclusions of the green selection: per receipt the first predicate it fails, in the declared order, and the contract paths that differ for `incompatible`."""
import json,sys

MAXIMUM_AGE=604800000
ORDER=["none","notGreen","badSignature","tooOld","notAfter","incompatible","noNewer"]


def exclusions(case):
    need=case["need"]
    waive=set(case.get("waive",[]))
    stale=case.get("installedStale",False)
    installed=case.get("installed")
    installed_at=max([r["at"] for r in case["rows"] if r["binary"]==installed and r["valid"]],default=0) if stale and installed else 0
    def passes(name,row):
        if name in waive:
            return True
        return {
            "none":lambda:row["triple"]==case["triple"],
            "notGreen":lambda:row["help"] and row["tool"],
            "badSignature":lambda:row["valid"],
            "tooOld":lambda:case["nowMs"]-row["at"]<=MAXIMUM_AGE,
            "notAfter":lambda:row["at"]>=need.get("notBeforeMs",0),
            "incompatible":lambda:all(row["contracts"].get(path)==digest for path,digest in need.get("contracts",{}).items()),
            "noNewer":lambda:not stale or (row["binary"]!=installed and row["at"]>installed_at),
        }[name]()
    out=[]
    for row in sorted(case["rows"],key=lambda r:(-r["at"],r["binary"])):
        failed=next((name for name in ORDER if not passes(name,row)),None)
        if failed is None:
            continue
        paths=sorted(path for path,digest in need.get("contracts",{}).items() if row["contracts"].get(path)!=digest) if failed=="incompatible" else []
        out.append([row["binary"],failed,paths])
    return out


if __name__=="__main__":
    print(json.dumps([exclusions(case) for case in json.load(sys.stdin)]))
