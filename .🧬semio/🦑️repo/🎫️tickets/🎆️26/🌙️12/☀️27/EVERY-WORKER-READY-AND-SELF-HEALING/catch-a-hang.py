"""🪤 Waits until one of the eight protected machines has sent neither report for the given minutes and then looks at it once a minute while that lasts, five times at most a silence. Reads only. Usage: catch-a-hang.py <minutes> <hours> <out folder>"""
import json,os,subprocess,sys,time
lim,end,out=float(sys.argv[1]),time.time()+3600*float(sys.argv[2]),sys.argv[3];B='/Users/Shared/semio-store/v1/origins/';L=os.path.dirname(os.path.abspath(__file__))+'/look-at-a-hang.py';n={}
def age(m):
    r=[]
    for f in('activity','attest'):
        try:r.append(json.load(open(f'{B}{m}/{f}.json'))['wallMs']/1000)
        except (OSError,ValueError,KeyError):pass
    return (time.time()-max(r))/60 if r else 0
while time.time()<end:
    for m in['g1-m'+x for x in('02','03','06','08','11','17','20','22')]:
        a=age(m)
        if a<lim:
            if n.pop(m,0):print(time.strftime('%T'),m,'REPORTS AGAIN',flush=True)
            continue
        if n.get(m,0)<5:
            n[m]=n.get(m,0)+1;print(time.strftime('%T'),m,'silent for %.1f min, look %d'%(a,n[m]),flush=True)
            try:print(subprocess.run([sys.executable,'-I',L,m,out],capture_output=True,text=True,errors='replace',timeout=100).stdout[:2500],flush=True)
            except subprocess.TimeoutExpired:print('the look took over 100 s',flush=True)
    time.sleep(45)
