"""🚨 Says at once when the sync program of any machine changes (`daemonDigest` or `code` in its attestation), a new record appears in the store's `v1/native` or `v1/fleet/green`, the hub's installed command or its record of a reinstall changes, or an unknown sealed copy with a sync program (`files/bin/repo-*`) in `v1/bootstrap/code`; a new folder there is looked at again for an hour, because its files come one by one. Store records only. Usage: daemon-digest-watch.py [machine being worked on…]"""
import json,os,sys,time,glob
O='/Users/Shared/semio-store/v1/origins/';N='/Users/Shared/semio-store/v1/native';G='/Users/Shared/semio-store/v1/fleet/green';leave=set(sys.argv[1:]);b={};shown=0
def native():
    r={}
    H=os.path.expanduser('~/.local/share/semio/repo')
    for x in [H+'/'+n for n in('current.json','dispatch-native.json','reinstall-last.json','reinstall-run.log','g')]+glob.glob(H+'/g/*'):
        try:r[x]=os.path.getmtime(x)
        except OSError: pass
    for d,_,fs in [w for q in(N,G) for w in os.walk(q)]:
        for f in fs:
            if not f.startswith('._'):
                try:r[d+'/'+f]=os.path.getmtime(d+'/'+f)
                except OSError: pass
    return r
C='/Users/Shared/semio-store/v1/bootstrap/code';TEN=set('ec77f5e2 a645ae15 e13d499a 004feaaf 48ceffa6 8c3af72f ebd201a7 76b62181 6660f907 a895dd8e'.split());first=True;names=set();young={};looked=0
def program(x):
    try:return [f for f in os.listdir(C+'/'+x+'/files/bin') if f.startswith('repo-')]
    except (FileNotFoundError,NotADirectoryError):return []
def sealed():
    global first,names
    now={x for x in os.listdir(C) if len(x)==64 and not x.startswith('.')}
    if first:
        have=[x for x in now if program(x)];first=False;names=now;print(time.strftime('%H:%M:%S'),len(now),'sealed copies,',len(have),'with a sync program:',sorted(x[:8] for x in have),flush=True);return [x for x in have if x[:8] not in TEN]
    for x in now-names: young[x]=time.time()
    names=now;hit=[x for x in young if program(x)]
    for x in [x for x,s in young.items() if time.time()-s>3600]: young.pop(x)
    return hit
n0=native();print(time.strftime('%H:%M:%S'),len(n0),'files in v1/native, v1/fleet/green and of the hub\'s installed command, newest',time.strftime('%d. %H:%M',time.localtime(max(n0.values()))) if n0 else '-',flush=True)
while True:
    for f in glob.glob(O+'g1-*/attest.json'):
        m=f.split('/')[-2]
        try:a=json.load(open(f))
        except (OSError,ValueError): continue
        k=(str(a.get('daemonDigest'))[:12],str(a.get('code'))[:12])
        if m not in b: b[m]=k
        elif b[m]!=k:
            print(time.strftime('%H:%M:%S'),'EVENT',m,'sync program was',b[m],'now',k,'(expected)' if m in leave else '',flush=True);b[m]=k
            if m not in leave: sys.exit()
    n=native()
    new=[x for x in n if n0.get(x)!=n[x]]
    if new: print(time.strftime('%H:%M:%S'),'EVENT new or changed (v1/native, v1/fleet/green, installed command of the hub):',[x[-110:] for x in new[:6]],flush=True);sys.exit()
    if time.time()-looked>180:
        looked=time.time()
        try:s=sealed()
        except OSError as e: s=[];print(time.strftime('%H:%M:%S'),'sealed copies not readable',e,flush=True)
        if s: print(time.strftime('%H:%M:%S'),'EVENT unknown sealed sync program:',[(x,program(x)) for x in s],flush=True);sys.exit()
    if time.time()-shown>21600: shown=time.time();c={};[c.setdefault(v[0],[]).append(m[3:]) for m,v in sorted(b.items())];print(time.strftime('%H:%M:%S'),c,flush=True)
    time.sleep(20)
