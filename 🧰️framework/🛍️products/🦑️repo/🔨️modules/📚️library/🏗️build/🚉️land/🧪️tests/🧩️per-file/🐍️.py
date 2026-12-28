"""🐍️ Independent oracle of the per-file fleet run: reads the fixture and prints, per case and file, where the file ran, why it runs here, the queue wait of every ask, the workers avoided at the last ask and the seconds slept. A simulated clock moves only by sleeps and by queued asks that time out. stdlib only."""
import json,sys
fixture=json.load(open(sys.argv[1],encoding="utf8"))
policy=fixture["policy"]
wait,poll=policy["waitSeconds"]*1000,policy["pollSeconds"]*1000
FAILURE={"i":("infrastructure",None),"w":("worker-policy","g1-m01"),"x":("fault","g1-m02"),"e":("expired","g1-m03")}
PREDICTED={"n":10_000,"l":10**9}
out=[]
for case in fixture["cases"]:
    clock=0;saturated=False;streak=0;rows=[]
    for script in case["files"]:
        turn=0;failed=0;until=None;queued=None;asks=[];avoided=[];slept=[];why=None
        while True:
            if streak>=policy["infrastructureRefusals"]:
                why="refused";reason="circuit-open";break
            letter=script[min(turn,len(script)-1)];turn+=1
            asks.append(0 if queued is None else queued/1000)
            seen=list(avoided)
            if letter in "pf":
                saturated=False;reason=None;break
            if letter in "bqnl":
                if letter=="q" and queued is not None:clock+=queued
                if until is None:until=clock+wait
                left=until-clock;predicted=PREDICTED.get(letter)
                if left<=0:
                    saturated=True;why="bound";reason="busy";break
                if predicted is not None and predicted>left:
                    why="predicted";reason="busy";break
                if saturated:
                    why="bound";reason="busy";break
                pause=min(left,max(1000,min(poll,predicted if predicted is not None else poll)))
                if queued is not None:
                    clock+=pause;slept.append(pause/1000)
                queued=max(1,until-clock)
                continue
            if letter=="t":
                why="refused";reason="no-endpoint";break
            reason,worker=FAILURE[letter]
            if worker is not None and worker not in avoided:avoided.append(worker)
            failed+=1
            if failed>=policy["attempts"]:
                why="attempts";break
            until=None;queued=None
        if reason is None:streak=0
        elif reason!="circuit-open":
            if streak<policy["infrastructureRefusals"]:streak=streak+1 if reason=="infrastructure" else 0
        rows.append({"ran":"fleet" if why is None else "here","why":why,"queued":asks,"avoided":seen if asks else [],"slept":slept})
    out.append(rows)
print(json.dumps(out))
