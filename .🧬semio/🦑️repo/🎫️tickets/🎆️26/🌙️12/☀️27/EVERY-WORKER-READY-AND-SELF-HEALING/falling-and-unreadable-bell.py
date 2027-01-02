"""🧱️ For a Mac whose disk falls while every read in its checkout hangs: asks its free disk every two minutes, and every six minutes for one small folder of the checkout. Rings when that folder can be read again (then secure first), or below <GiB>. Reads only; ends its own question together with the ssh it started. Usage: falling-and-unreadable-bell.py <g1-m06> <GiB> <hours> <log>"""
import json,os,signal,subprocess,sys,time
m,low,hours,log=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),sys.argv[4]
def ask(verb,inp=None,wait=40):
    p=subprocess.Popen(["repo","fleet","mesh","call",m,verb,"--json",*(["--input="+json.dumps(inp,ensure_ascii=False)] if inp else [])],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True,cwd="/Users/ueli/Documents/semio",env={**os.environ,"SEMIO_LANGUAGE":"en"},start_new_session=True)
    try:q=p.communicate(timeout=wait)[0];return json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0].get("result")
    except ValueError:return None
    except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGTERM);p.wait();return None
def say(*x):
    t=" ".join(map(str,(time.strftime("%T"),*x)));print(t,flush=True);open(log,"a",encoding="utf8").write(t+"\n")
end=time.time()+hours*3600;k=0;mute=0
while time.time()<end:
    r=ask("status");f=r["diskFreeBytes"]/2**30 if r else None;mute=0 if r else mute+1
    w=ask("listing",{"dirs":[".🧬semio"]}) if k%3==0 else "not asked";k+=1
    say(m,"no answer" if f is None else f"{f:.2f} GiB, load {r['load']}","| checkout:","hangs" if w is None else w if isinstance(w,str) else "READABLE")
    if isinstance(w,dict) and w["rows"] and "entries" in w["rows"][0]:say("RING",m,"its checkout can be read again: secure first");break
    if f is not None and f<low:say("RING",m,"below",low,"GiB");break
    if mute>4:say("RING",m,"gives no answer five times in a row");break
    time.sleep(120)
