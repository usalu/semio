"""🚫 Independent oracle of the fast refusal: what a request can never get is decided at once, from the host alone. The most a host can ever give one request is floor(max(0, total - floor - interactive reserve) * budgetBasisPoints / 10000); a request whose declared hard floor (`minimumMegabytes`) is exactly that is admitted on an idle host, one megabyte more is refused with the reason `never` at its first decision, however long it waited (a request without a declared hard floor is never refused for its size, the gate reshapes it). Prints one row per host and per side of the limit.
@see ./🔣️.json"""
import json,os,sys
here=os.path.dirname(os.path.abspath(__file__))
policy=json.load(open(os.path.join(here,"../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"),encoding="utf-8"))["hostCapacity"]
vectors=json.load(open(os.path.join(here,"🔣️.json"),encoding="utf-8"))
memory=policy["memory"]
rows=[]
for total in vectors["hosts"]:
    floor=min(total,max(memory["floorMinimumMegabytes"],min(memory["floorMaximumMegabytes"],total*memory["floorBasisPoints"]//10000)))
    reserve=min(total,max(memory["interactiveReserveMinimumMegabytes"],min(memory["interactiveReserveMaximumMegabytes"],total*memory["interactiveReserveBasisPoints"]//10000)))
    limit=max(0,total-floor-reserve)*memory["budgetBasisPoints"]//10000
    rows.append({"total":total,"megabytes":limit,"verdict":"admit","reason":None})
    rows.append({"total":total,"megabytes":limit+1,"verdict":"wait","reason":"never"})
json.dump(rows,sys.stdout)
