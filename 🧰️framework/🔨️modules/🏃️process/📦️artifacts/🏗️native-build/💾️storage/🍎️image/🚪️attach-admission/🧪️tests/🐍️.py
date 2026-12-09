"""🐍️ Independent oracle for the attach admission: reads the start and end log of several processes and reports the largest number of them that held the slot at the same instant (a sweep over the sorted events) and how many ran."""
import json,sys
events=[]
for line in open(sys.argv[1]):
    kind,pid,at=line.split()
    events.append((float(at),0 if kind=="E" else 1,pid))
events.sort()
current=peak=0
for _,kind,_ in events:
    current+=1 if kind==1 else -1
    peak=max(peak,current)
print(json.dumps({"peak":peak,"ran":sum(1 for event in events if event[1]==1)}))
