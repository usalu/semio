"""🎐️ Independent model of `laneImagesToLetGoV1`: reads the cases from standard input and prints what goes and how many are missing."""
import heapq,json,sys
BUSY=("claimed","live","restartHold","reserved","held")
def choose(case):
    if case["attached"]<case["from"]:return {"go":[],"missing":0}
    surplus=case["attached"]+case["needed"]+1-case["from"];heap=[]
    for lane in case["lanes"]:
        if lane["attached"] and lane["lastUseMs"] is not None and not any(lane[flag] for flag in BUSY):heapq.heappush(heap,(lane["lastUseMs"],lane["id"]))
    go=[]
    while heap and len(go)<surplus:go.append(heapq.heappop(heap)[1])
    return {"go":go,"missing":surplus-len(go)}
print(json.dumps([choose(case) for case in json.load(sys.stdin)["cases"]]))
