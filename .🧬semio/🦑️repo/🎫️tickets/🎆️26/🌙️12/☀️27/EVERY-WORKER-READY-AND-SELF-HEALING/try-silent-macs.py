"""🔕️ Asks every Mac that counts as silent with one `ping` every <hours> and writes each try with its answer into `silent-macs-tried.tsv`, so that "silent" has the date of the last try, not only of the last answer. Rings and ends when one answers. Usage: try-silent-macs.py <hours between> <days> <g1-m04>…"""
import json,os,signal,subprocess,sys,time
every,days,M=float(sys.argv[1])*3600,float(sys.argv[2]),sys.argv[3:];end=time.time()+days*86400
def ping(m):
    p=subprocess.Popen(["repo","fleet","mesh","call",m,"ping","--json"],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True,cwd="/Users/ueli/Documents/semio",env={**os.environ,"SEMIO_LANGUAGE":"en"},start_new_session=True)
    try:q=p.communicate(timeout=30)[0];r=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]
    except ValueError:return False,"no readable answer"
    except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGTERM);p.wait();return False,"no answer in 30 s"
    return r.get("ok") is True,"ANSWERS" if r.get("ok") else str(r.get("error") or ((r.get("notice") or {}).get("params") or {}).get("error") or "refused")[:120]
while time.time()<end:
    time.sleep(every);up=[]
    for m in M:
        ok,why=ping(m);open("silent-macs-tried.tsv","a",encoding="utf8").write("\t".join((time.strftime("%Y-%m-%d %T"),m,why,"",""))+"\n");up+=[m] if ok else []
    if up:print(time.strftime("%T"),"RING answers again:",*up,flush=True);break
