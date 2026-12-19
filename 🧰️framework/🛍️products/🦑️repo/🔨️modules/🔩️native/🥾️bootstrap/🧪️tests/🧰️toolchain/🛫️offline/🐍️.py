"""🛫️ Independent model of the offline toolchain check: reads the vectors and prints whether each pinned toolchain is complete without the network.
@see ./🔣️.json
"""
import json,re,sys
V=json.load(open(sys.argv[1],encoding="utf-8"))
def satisfied(arguments):
    channel,rest=arguments[0],arguments[1:]
    if not (re.fullmatch(r".*-\d{4}-\d{2}-\d{2}",channel) or re.fullmatch(r"\d+\.\d+\.\d+.*",channel)): return False
    if channel not in V["installed"]: return False
    components,targets=V["components"],V["targets"]
    if not any(c.startswith("rustc-") for c in components) or not any(c.startswith("cargo-") for c in components): return False
    i=0
    while i<len(rest):
        flag=rest[i]
        if flag=="-c":
            item=rest[i+1];name=item[:-len("-preview")] if item.endswith("-preview") else item
            if not ({item,name}&set(components) or any(f"{name}-{target}" in components for target in targets)): return False
            i+=2
        elif flag=="-t":
            if rest[i+1] not in targets: return False
            i+=2
        elif flag=="--profile": i+=2
        else: i+=1
    return True
print(json.dumps([satisfied(case["arguments"]) for case in V["cases"]]))
