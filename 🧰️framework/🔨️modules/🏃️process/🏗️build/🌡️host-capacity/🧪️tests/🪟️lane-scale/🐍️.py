"""🪟 Independent oracle of the host-scaled light lane: the lane is min(megabytes, floor(total * scaleBasisPoints / 10000)), the floor is the clamped share of the host, and a heavy request of `megabytes` is admitted exactly when the available memory covers floor, lane and request. Prints one row per host and edge as JSON."""
import json,os,sys
here=os.path.dirname(os.path.abspath(__file__))
policy=json.load(open(os.path.join(here,"../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"),encoding="utf-8"))["hostCapacity"]
vectors=json.load(open(os.path.join(here,"🔣️.json"),encoding="utf-8"))
memory=policy["memory"];lane=policy["lightLane"]
rows=[]
for total in vectors["hosts"]:
    floor=min(memory["floorMaximumMegabytes"],max(memory["floorMinimumMegabytes"],total*memory["floorBasisPoints"]//10000))
    size=min(lane["megabytes"],total*lane["scaleBasisPoints"]//10000)
    need=floor+size+vectors["request"]["megabytes"]
    for edge in vectors["edges"]:
        rows.append({"total":total,"available":need+edge,"lane":size,"verdict":"admit" if edge>=0 else "wait"})
json.dump(rows,sys.stdout)
