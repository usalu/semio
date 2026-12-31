"""👀️ Asks the hub's cache server once a second whether it answers (any HTTP status counts), and every 10 s which process listens and whether that very process holds `.server.open`. Reads only. Ends with 0 when the listening process holds the file, with 2 after the given hours.
Usage: python3 -I watch-cache-handover.py <address:port> <hours>"""
import subprocess,sys,time,urllib.error,urllib.request
where,end=sys.argv[1],time.time()+3600*float(sys.argv[2]);F="/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server/v1/.server.open"
say=lambda *w:print(time.strftime("%H:%M:%S"),*w,flush=True)
run=lambda *w:set(subprocess.run(["lsof","-nP","-t",*w],capture_output=True,text=True).stdout.split())
def answers():
    try:urllib.request.urlopen(f"http://{where}/",timeout=5)
    except urllib.error.HTTPError:return True
    except OSError:return False
    return True
down=None;server=None;tick=0;slow=0
while time.time()<end:
    began=time.time();ok=answers();took=time.time()-began;slow=max(slow,took)
    if not ok and down is None:down=began;say("NO ANSWER")
    if ok and down is not None:say(f"answers again after {time.time()-down:.1f} s");down=None
    if tick%10==0:
        now=run(f"-iTCP@{where}","-sTCP:LISTEN");held=run("--",F)
        if now and now!=server:say("listening:",*sorted(now),"before:",*(sorted(server) if server else ["-"]),f"slowest answer so far {slow:.2f} s");server=now
        if now and now<=held and down is None:say("HELD: the listening process",*sorted(now),"holds .server.open",f"slowest answer {slow:.2f} s");sys.exit(0)
    tick+=1;time.sleep(max(0,1-(time.time()-began)))
say("time is up, .server.open not held by the listening process; slowest answer",f"{slow:.2f} s");sys.exit(2)
