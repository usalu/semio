import json,statistics,sys

def quantile(values,basis_points):
    ordered=sorted(values)
    rank=(len(ordered)-1)*basis_points/10000
    low=int(rank)
    high=min(low+1,len(ordered)-1)
    return ordered[low]+(ordered[high]-ordered[low])*(rank-low)

def class_peak(samples,ceiling,rules):
    recent=samples[::-1][:rules["maximumSamples"]]
    if len(recent)<rules["minimumSamples"]:
        return None
    complete=[peak for peak in recent if peak<ceiling]
    basis=complete if len(complete)>=rules["minimumSamples"] else recent
    newest=recent[:rules["recentSamples"]]
    cap=max(newest) if len(newest)>=rules["recentSamples"] else float("inf")
    return max(0,min(-(-quantile(basis,rules["quantileBasisPoints"])//1),cap,ceiling))

def main():
    doc=json.load(sys.stdin)
    classes={}
    for row in doc["history"]:
        narrow=row["kind"] not in (None,"all")
        for peak in row["peaks"]:
            bounded=max(1,min(peak,doc["ceilingMegabytes"]))
            for name in ["all"]+(["kind:"+row["kind"]] if narrow else [])+["scope:"+row["scope"]]:
                classes.setdefault(name,[]).append(bounded)
    out=[]
    for query in doc["queries"]:
        own=class_peak(classes.get("scope:"+query["scope"],[]),doc["ceilingMegabytes"],doc)
        if own is not None:
            out.append(own)
            continue
        out.append(class_peak(classes.get("kind:"+query["kind"],[]),doc["ceilingMegabytes"],doc) or 0)
    print(json.dumps([int(value) for value in out]))

main()
