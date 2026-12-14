import glob,json,os,sys
root='/Users/ueli/Documents/semio/';st='/Volumes/semio-store/v1/'
T=root+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-suites/landing/'
D='🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/'
need={D+d+'/🥒️.feature' for d in os.listdir(root+D) if os.path.isfile(root+D+d+'/🥒️.feature') and b'@mode-' not in open(root+D+d+'/🥒️.feature','rb').read()}
def blob(s):
    for p in(st+'blobs/'+s[:2]+'/'+s,st+'blobs/'+s[:2]+'/'+s[2:],st+'blobs/'+s[:2]+'/'+s[2:4]+'/'+s):
        if os.path.isfile(p):return open(p,'rb').read()
ev={}
for p in glob.glob(st+'origins/*/segments/*.jsonl'):
    for l in open(p,errors='ignore'):
        try:e=json.loads(l)
        except:continue
        q=e.get('path')
        if q in need and e.get('operation')=='put' and e.get('sha256'):
            t=e.get('wallMs') or int(str(e.get('hlc','0')).split('-')[0])
            ev.setdefault(q,[]).append((t,e['sha256']))
ok=[];miss=[]
for q in sorted(need):
    done=False
    for t,s in sorted(ev.get(q,[]),reverse=True):
        b=blob(s)
        if b and b'@mode-' in b and b'@id-' in b:
            if '--apply' in sys.argv:
                open(root+q,'wb').write(b)
                d=T+q;os.makedirs(os.path.dirname(d),exist_ok=True);open(d,'wb').write(b)
            ok.append(q.split('/')[-2]);done=True;break
    if not done:miss.append(q.split('/')[-2])
print(len(need),'restorable',len(ok),'missing',miss)
