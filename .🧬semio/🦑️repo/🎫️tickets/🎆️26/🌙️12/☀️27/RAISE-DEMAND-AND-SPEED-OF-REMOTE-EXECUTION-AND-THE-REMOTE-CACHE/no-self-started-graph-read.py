"""🧯️ Stopgap until `a-whole-graph-is-read-on-request` is live: ends each whole graph read that the graph service of the hub started by itself (reason "refresh" in its record), by the service's own way (SIGINT to the runner, which records the end and keeps the project records). A read somebody asked for has another reason and is never touched. Ends by itself after <hours>, or half an hour after the graph role asks the switch on live (it restarts by itself within that time). Usage, from the checkout root on the hub: python3 -I no-self-started-graph-read.py <hours> <log>"""
import json,os,signal,subprocess,sys,time
R=".cache/f/graph-server/read-record.json";end=time.time()+3600*float(sys.argv[1]);log=sys.argv[2];G="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🕸️graph"
def say(*w):open(log,"a").write(time.strftime("%Y-%m-%dT%H:%M:%S ")+" ".join(map(str,w))+"\n")
say("watches, pid",os.getpid())
while time.time()<end:
    if "graphRefreshesItselfV1()" in open(G+"/🟦️.ts",encoding="utf8").read() and time.time()-os.path.getmtime(G+"/🟦️.ts")>1800:say("the switch has been on live for 30 minutes, ends");break
    try:
        d=json.load(open(R));p=d["runner"]
        if d["reason"]=="refresh" and d["status"] is None and time.time()*1000-d["beatMs"]<120000 and R.split("/")[-1] in subprocess.run(["ps","-ww","-o","command=","-p",str(p)],capture_output=True,text=True,errors="replace").stdout:
            os.kill(p,signal.SIGINT);say("ended the self-started read of",time.strftime("%T",time.localtime(d["startedMs"]/1000)),"runner",p);time.sleep(30)
    except (OSError,ValueError,KeyError):pass
    time.sleep(10)
say("ended")
