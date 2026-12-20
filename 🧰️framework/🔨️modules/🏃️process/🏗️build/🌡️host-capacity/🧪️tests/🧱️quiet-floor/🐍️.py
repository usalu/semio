"""🧱️ Independent model of the least quiet reservation: the graph read lives `graphLiveMegabytes` MB and the process gate settles from `softPercent` of its grant, so the grant must be at least live * 100 / softPercent, rounded up; prints that figure.
@see ./🧪️vectors.json
@see ../../🌦️forecast/🟦️.ts
"""
import json,math,sys
vectors=json.load(open(sys.argv[1],encoding="utf-8"))
soft=json.load(open(sys.argv[2],encoding="utf-8"))["definitions"]["Policy"]["const"]["softPercent"]
print(math.ceil(vectors["graphLiveMegabytes"]*100/soft))
