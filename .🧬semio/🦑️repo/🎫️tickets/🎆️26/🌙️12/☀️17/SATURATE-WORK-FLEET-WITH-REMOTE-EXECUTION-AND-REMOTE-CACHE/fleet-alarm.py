"""🚨️ One line per change of state: hub disk in steps, tools that cannot be promoted, hub services, the hold of the store compaction, workers with little disk, memory danger, silence, or a sync that sends nothing. Usage: python3 -u -I fleet-alarm.py [--once]"""
import glob,json,os,shutil,socket,subprocess,sys,time
R='/Users/ueli/Documents/semio/';V='/Users/Shared/semio-store/v1/';HOLD=R+'🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗜️compaction/✋️hold/🔣️.json'
SILENT={'g1-m'+n for n in '01 02 03 06 08 11 12 15 17 20 22'.split()};last={};since={};calm={};born=time.time()
def tell(key,state,text=''):
    if last.get(key,'ok')!=state:print(time.strftime('%T'),key,state,text,flush=True)
    last[key]=state
def step(value,steps,before,slack):
    now=next((f'below {s}' for s in steps if value<s),'ok')
    if before.startswith('below') and now!=before:
        old=float(before.split()[1])
        if value>=old and value<old+slack:return before
    return now
def hub():
    free=shutil.disk_usage('/System/Volumes/Data').free/2**30;tell('hub disk',step(free,(28,31,34),last.get('hub disk','ok'),3),f'GiB ({free:.1f} free)')
    p=R+'.cache/f/launcher-refusal.json'
    try:bad=os.path.getmtime(p)>born-60 and time.time()-os.path.getmtime(p)<900;text=json.load(open(p))['message'].split(' / ')[0][:260] if bad else ''
    except (OSError,ValueError,KeyError):bad,text=False,''
    tell('tools','not promotable' if bad else 'ok',text)
    for name,port in (('cache',6094),('execution',8980),('mesh',22977)):
        for _ in range(3):
            try:socket.create_connection(('192.168.178.70',port),3).close();tell(name,'ok');break
            except OSError:time.sleep(5)
        else:tell(name,'DOWN')
    try:held=json.load(open(HOLD)).get('held') is not False
    except (OSError,ValueError):held=True
    try:lock=os.path.getmtime(V+'compaction.lock')>time.time()+3600
    except OSError:lock=False
    tell('store hold','ok' if held and lock else 'OPEN',f'tree {held}, lock {lock}')
    rows=subprocess.run(['ps','-Ao','command'],capture_output=True,text=True).stdout.split('\n')
    tell('compaction','RUNNING' if any(('script.ts compact' in r or 'replica compact' in r) and not any(x in r for x in ('test','zsh','--store')) for r in rows) else 'ok')
def workers():
    for p in glob.glob(V+'origins/g1-m*/host.json'):
        name=p.split('/')[-2]
        try:d=json.load(open(p));age=time.time()-d['atMs']/1000;free=d['disk']['freeBytes']/2**30
        except (OSError,ValueError,KeyError,TypeError):continue
        if age>86400:continue
        try:
            ground=json.load(open(os.path.dirname(p)+'/attest.json')).get('publishGround')
            files=glob.glob(os.path.dirname(p)+'/segments/*');newest=max(map(os.path.getmtime,files)) if files else 0
            if name in SILENT:tell(name+' own changes','LEAVING NOW' if newest>born else 'ok',time.strftime('%T',time.localtime(newest)))
            if ground:tell(name+' sending','ok' if ground=='ok' else 'STOPPED, ground '+ground,'(sends own changes again)' if ground=='ok' else '')
            if ground=='ok':
                w=json.load(open(os.path.dirname(p)+'/activity.json'));turn=max(w['turnMs'],w['wallMs']-w['sinceMs'])/1000
                tell(name+' sync turns','SLOW' if turn>(200 if last.get(name+' sync turns')=='SLOW' else 300) else 'ok',f'{turn:.0f} s, watchdog at 1200: slow-machine-recipe.md')
        except (OSError,ValueError,KeyError,TypeError):pass
        tell(name,'silent' if age>900 else 'ok',f'{age/60:.0f} min')
        if age<900:tell(name+' disk',step(free,(2,6),last.get(name+' disk','ok'),2),f'GiB ({free:.1f} free)')
        try:
            m=json.load(open(os.path.dirname(p)+'/memory.json'))
            events=max([x['megabytes'] for x in (m.get('others') or [])+(m.get('daemons') or []) if 'fseventsd' in x.get('command',x.get('name',''))] or [0]) if time.time()-m['atMs']/1000<300 else 0
            tell(name+' file events','fseventsd OVER 4 GB, may be deaf' if events>(3000 if 'OVER' in last.get(name+' file events','') else 4000) else 'ok')
            if m.get('level')=='danger' and time.time()-m['atMs']/1000<300:since.setdefault(name,time.time());calm.pop(name,None)
            else:calm.setdefault(name,time.time())
            if name in calm and time.time()-calm[name]>120:since.pop(name,None)
            tell(name+' memory','DANGER for 3 minutes' if name in since and time.time()-since[name]>180 else 'ok')
        except (OSError,ValueError,KeyError,TypeError):pass
told=set()
def healers():
    for p in glob.glob(V+'fleet/heal/audit/*.jsonl'):
        if os.path.getmtime(p)<born-900:continue
        with open(p,'rb') as f:f.seek(max(0,os.path.getsize(p)-60000));rows=f.read().split(b'\n')
        for row in rows:
            try:e=json.loads(row)
            except ValueError:continue
            key=(e.get('peer'),e.get('action'),e.get('atMs'),e.get('outcome'))
            if e.get('atMs',0)/1000<born-120 or e.get('peer') not in SILENT or e.get('action') not in ('rebaseline','restart-wedged','restart-replica','direct-restart','adopt-code','sync-on') or key in told:continue
            told.add(key);print(time.strftime('%T',time.localtime(e['atMs']/1000)),'HEALER',e.get('healer'),'->',*key[:2],e.get('outcome'),str((e.get('notice') or {}).get('en'))[:200],flush=True)
while True:
    for part in (hub,workers,healers):
        try:part();tell('alarm '+part.__name__,'ok')
        except Exception as error:tell('alarm '+part.__name__,'FAILED',str(error)[:200])
    if '--once' in sys.argv:print('checked',len(last),'states:',{k:v for k,v in last.items() if v!='ok'} or 'all ok');break
    time.sleep(25)
