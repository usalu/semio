"""🕯️ Asks one unwell Mac every twenty minutes one thing (verb `status`) and, between, only the network (one ping a minute, which costs it nothing worth naming). Everything goes to the log. RING, then the end: it answers again within 15 seconds; or its network has been silent for three minutes (off, or starting). Usage: ask-seldom.py <m21> <host> <hours> <log>"""
import json,os,re,subprocess,sys,time
m,host,hours,log=sys.argv[1:5];end=time.time()+float(hours)*3600;asked=time.time();mute=0
def say(*x):
    with open(log,"a") as h:print(time.strftime("%d. %T"),*x,file=h)
    print(time.strftime("%d. %T"),*x,flush=True)
say("asking",m,"every twenty minutes")
while time.time()<end:
    time.sleep(60);mute=0 if subprocess.run(["ping","-c","2","-W","3000",host],capture_output=True).returncode==0 else mute+1
    if mute==3:say("RING the network of",m,"has been silent for three minutes: off, or starting");sys.exit(0)
    if time.time()-asked<1200:continue
    asked=t=time.time()
    try:q=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"status","--json"],capture_output=True,text=True,timeout=120,env={**os.environ,"SEMIO_LANGUAGE":"en"}).stdout
    except subprocess.TimeoutExpired:q=""
    s=time.time()-t;r=re.search(r'"uptimeSeconds":(\d+),"load":([\d.]+)',q);say(f"answer after {s:.0f} s, load {r[2]}, up for {int(r[1])/3600:.1f} h" if r else f"no answer, {s:.0f} s")
    if r and s<15:say("RING",m,"answers quickly again");sys.exit(0)
