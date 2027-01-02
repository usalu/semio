"""📮️ The one place that asks a Mac for files or folders. A file that is not there is the answer None; every other missing answer (the Mac does not answer, too large, protected, not a file, left for the next call and never given, cut off, not mentioned at all) ends the program with its reason and is never taken for "the same" or "not there". Usage: import ask_mac; ask_mac.read(mac, paths) -> {path: None or {sha256, bytes, mtimeMs, data}}, ask_mac.listing(mac, folders) -> {folder: None or [(name, kind, size, mtimeMs)]}; large=True lets a too large file through as {"tooLarge": True}. Test: python3 -I ask_mac.py"""
import base64,hashlib,json,os,subprocess,sys
ALONE=os.path.join(os.path.dirname(os.path.abspath(__file__)),'macs-to-leave-alone.tsv')
class NoAnswer(SystemExit):pass
def _run(mac,op,payload):
    alone=dict(l.split('\t',1) for l in open(ALONE,encoding='utf8').read().splitlines() if '\t' in l) if os.path.isfile(ALONE) else {}
    if mac in alone:raise NoAnswer(f'NOT ASKED, {mac} is to be left alone: {alone[mac]}')
    for left in (1,0):
        try:
            r=subprocess.run(['repo','fleet','mesh','call',mac,op,'--json','--language=en','--input='+json.dumps(payload,ensure_ascii=False)],capture_output=True,text=True,timeout=60);o=json.loads(r.stdout)
            if o.get('ok') and isinstance(o.get('result',{}).get('rows'),list):return o['result']
            why=str(o)[:200]
        except (subprocess.TimeoutExpired,ValueError) as x:why=type(x).__name__
    raise NoAnswer(f'NO ANSWER from {mac} to {op}: {why}')
def _all(mac,op,field,name,wanted,step,run):
    out={};todo=list(dict.fromkeys(wanted))
    while todo:
        part=todo[:step];res=run(mac,op,{field:part})
        if res.get('truncated'):raise NoAnswer(f"CUT OFF by {mac}: {res['truncated']}")
        rows={r[name]:r for r in res['rows']};rest=set(res.get('rest') or []);given=[p for p in part if p in rows]
        silent=[p for p in part if p not in rows and p not in rest]
        if silent:raise NoAnswer(f'{mac} says nothing about {silent[:3]}')
        if not given:raise NoAnswer(f'{mac} gives nothing of {part[:3]}, all left for a next call')
        out.update((p,rows[p]) for p in given);todo=[p for p in todo if p not in rows]
    return out
def read(mac,paths,large=False,run=_run):
    out={}
    for p,r in _all(mac,'read','paths','path',paths,20,run).items():
        if r.get('error')=='missing':out[p]=None;continue
        if large and r.get('error')=='too-large':out[p]={'tooLarge':True};continue
        if r.get('error') or not r.get('sha256') or 'base64' not in r:raise NoAnswer(f"{mac} does not give {p}: {r.get('error') or 'no content'}")
        d=base64.b64decode(r['base64'])
        if hashlib.sha256(d).hexdigest()!=r['sha256']:raise NoAnswer(f'{mac} gives {p} with another sum than it says')
        out[p]={'sha256':r['sha256'],'bytes':len(d),'mtimeMs':r['mtimeMs'],'data':d}
    return out
def listing(mac,folders,run=_run):
    out={}
    for d,r in _all(mac,'listing','dirs','dir',folders,60,run).items():
        if r.get('error')=='missing':out[d]=None;continue
        if r.get('error') or not isinstance(r.get('entries'),list):raise NoAnswer(f"{mac} does not list {d}: {r.get('error') or 'no entries'}")
        out[d]=[tuple(e[:4]) for e in r['entries']]
    return out
def _test():
    good=lambda p:{'path':p,'sha256':hashlib.sha256(p.encode()).hexdigest(),'base64':base64.b64encode(p.encode()).decode(),'mtimeMs':1}
    def says(rows,rest=(),cut=()):return lambda m,o,i:{'rows':rows(i[next(iter(i))]),'rest':[p for p in rest if p in i[next(iter(i))]],'truncated':list(cut)}
    assert read('m',['a','b'],run=says(lambda p:[good(p[0]),{'path':p[1],'error':'missing'}]))['b'] is None
    calls=[]
    def half(m,o,i):calls.append(i);return {'rows':[good(i['paths'][0])],'rest':i['paths'][1:]}
    assert len(read('m',['a','b','c'],run=half))==3 and len(calls)==3
    for bad in (says(lambda p:[{'path':p[0],'error':'too-large'}]),says(lambda p:[{'path':p[0],'error':'protected'}]),says(lambda p:[]),says(lambda p:[],rest=['a']),says(lambda p:[{**good('a'),'sha256':'0'}]),says(lambda p:[good('a')],cut=['a'])):
        try:read('m',['a'],run=bad)
        except NoAnswer:continue
        raise AssertionError('a missing answer passed')
    assert read('m',['a'],large=True,run=says(lambda p:[{'path':'a','error':'too-large'}]))['a']=={'tooLarge':True}
    assert listing('m',['d'],run=says(lambda p:[{'dir':'d','error':'missing'}]))['d'] is None
    print('ok, nine cases')
if __name__=='__main__':_test()
