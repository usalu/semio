"""🐢 One whole look at a Mac in need, and only while it can bear it: `secure-unsent.py look`, started here and ended by this program (its own child, nothing else) when the Mac has less than <floor> GiB free or has given no sign for ten minutes. Starts only with <floor>+1 GiB and normal pressure, and waits for that up to <hours>. Usage: look-while-it-has-room.py <m15> <floor> <hours> <log>"""
import json,os,subprocess,sys,time
m,floor,hours,log=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),sys.argv[4];S=f"/Users/Shared/semio-store/v1/origins/g1-{m}/";H=os.path.dirname(os.path.abspath(__file__));end=time.time()+hours*3600
def say(*x):
    with open(log,"a") as h:print(time.strftime("%d. %T"),*x,file=h)
    print(time.strftime("%d. %T"),*x,flush=True)
def now():
    h=json.load(open(S+"host.json"));a=json.load(open(S+"activity.json"));return h["disk"]["freeBytes"]/2**30,h["memory"]["pressure"],time.time()-max(h["atMs"],a["wallMs"])/1000
while True:
    f,p,age=now()
    if f>=floor+1 and p=="normal" and age<60:break
    if time.time()>end:say("never had room:",round(f,2),p);sys.exit(3)
    time.sleep(30)
say("starts",m,round(f,2),"GiB");q=subprocess.Popen([sys.executable,"-B","-u",H+"/secure-unsent.py","look",m],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,cwd=H)
while q.poll() is None:
    time.sleep(10);f,p,age=now()
    if f<floor or age>600:q.terminate();say("ENDED EARLY:",round(f,2),"GiB, last sign",round(age),"s ago");break
say("exit",q.wait(),(q.stdout.read() or "").strip()[-700:]);say("now",[round(now()[0],2),now()[1]])
