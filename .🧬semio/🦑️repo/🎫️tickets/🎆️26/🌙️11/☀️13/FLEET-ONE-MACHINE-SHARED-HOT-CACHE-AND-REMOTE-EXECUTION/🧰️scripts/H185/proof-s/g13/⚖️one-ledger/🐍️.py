#!/usr/bin/env python3
"""⚖️ Independent oracle of the scheduler admission against the capacity ledger. It shares no code with `../🟦️.ts` and reads only the closed policy of the schema. A world is a host (budget, ledger room), running jobs (estimate, age) and queued jobs (estimate, age, in submission order) of one agent; the oracle prints which queued jobs start, in order.
usage: 🐍️.py generate <seed> <count>   print `count` JSON lines of seeded worlds with their starts
Python 3.9 compatible."""
import json,os,random,sys
HERE=os.path.dirname(os.path.abspath(__file__))
SCHEMA=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf8"))
POLICY=SCHEMA["definitions"]["Policy"]["const"]

def starts(world):
    aging=POLICY["agingMs"];window=POLICY["startingMs"];limit=POLICY["maxConcurrent"];per_agent=POLICY["maxPerAgent"]
    room=world["roomMegabytes"];running=len(world["running"])
    starting=sum(j["reserve"] for j in world["running"] if j["age"]<window)
    queue=[dict(j) for j in world["queued"]];out=[]
    def rank(j): return min(2,1+j["age"]//aging)
    def pick(jobs):
        if not jobs: return None
        top=max(rank(j) for j in jobs);return [j for j in jobs if rank(j)==top][0]
    while queue and running<limit and running<per_agent:
        def fits(j): return running==0 or starting+j["reserve"]<=room
        head=pick(queue)
        chosen=head if fits(head) else (pick([j for j in queue if fits(j)]) if head["age"]<aging else None)
        if chosen is None: break
        queue.remove(chosen);out.append(chosen["id"]);starting+=chosen["reserve"];running+=1
    return out

def generate(seed,count):
    rng=random.Random(seed);rows=[]
    for n in range(count):
        budget=rng.choice([4096,8192,16384,32768]);room=rng.choice([0,budget//8,budget//4,budget//2,budget*3//4,budget])
        running=[{"id":"r%d"%i,"reserve":rng.choice([512,1024,2048,4096,8192]),"age":rng.choice([0,5000,19999,20000,60000,3600000])} for i in range(rng.randint(0,4))]
        queued=[{"id":"q%d"%i,"reserve":rng.choice([256,512,1024,2048,4096,8192,16384]),"age":rng.choice([0,1000,59999,60000,120000])} for i in range(rng.randint(1,5))]
        world={"id":"w%d-%d"%(seed,n),"budgetMegabytes":budget,"roomMegabytes":room,"running":running,"queued":queued}
        world["starts"]=starts(world);rows.append(world)
    return rows

if __name__=="__main__":
    if len(sys.argv)==4 and sys.argv[1]=="generate":
        for row in generate(int(sys.argv[2]),int(sys.argv[3])): print(json.dumps(row))
    else: sys.exit("usage")
