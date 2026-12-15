#!/usr/bin/env python3
"""Read-only (flight 69 rules: the manifest counts only with basis journal at equal cursors and equal heads; basis none or save never lifts): one line per retired worker with each condition of the lift run book met (ok) or missing. Reads the store and the gate verb status only; writes nothing. Usage: lift-check.py [--code <digest prefix>] [--hard-gib 16] [origin ...] Disk rule (flight 69 run book, section 47): free >= refold peak (1.7 GiB per 450,000 files, from the run book) + --margin-gib (default 2) + growth of images (declared minus allocated, per image that can still grow); the status gives no declared image size, so the term is not guessed: with the gate floor (status disk.floorBytes, shared statfs reader) disk=ok needs free >= floor, below floor or peak+margin it prints --, and without a floor in the status it prints ?? (unknown). The warden level (hard below min(15 GiB, 6 percent), soft below min(25 GiB, 12 percent) of the volume) is named in the missing list."""
import glob,json,os,re,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
STORE=os.environ.get('LIFT_CHECK_STORE','/Users/Shared/semio-store/v1');HOME=os.path.expanduser('~');MESH=f'{HOME}/Library/Application Support/semio/fleet/mesh'
BUN='/Users/ueli/.local/bin/bun';VERDICT=os.path.join(os.path.dirname(os.path.abspath(__file__)),'lift-verdict.ts')
args=sys.argv[1:];code=None;margin=2.0;only=[]
while args:
    a=args.pop(0)
    if a=='--code':code=args.pop(0)
    elif a=='--margin-gib':margin=float(args.pop(0))
    else:only.append(a)
def load(path):
    try:return json.load(open(path))
    except Exception:return None
bun=sorted(glob.glob(f'{HOME}/Library/Caches/semio/runtimes/bun/*/bun'))[:1]
def gate(origin):
    if not bun or os.environ.get('LIFT_CHECK_NO_GATE'):return None
    try:
        out=subprocess.run([bun[0],'mesh.mjs','call',origin,'status'],cwd=MESH,capture_output=True,text=True,timeout=110).stdout
        return json.loads(out)['result']
    except Exception:return None
def pinned_boot():
    pins=load(f'{STORE}/bootstrap/event-pins.json') or {};digest=(pins.get('pins') or {}).get(str(max(map(int,pins['pins']))) ) if pins.get('pins') else None
    if not digest:return None
    for path in glob.glob(f'{STORE}/bootstrap/code/{digest}/files/*/*/*/*/*/*/🥾️entry/🟨️.mjs')+glob.glob(f'{STORE}/bootstrap/code/{digest}/files/**/🥾️entry/🟨️.mjs',recursive=True):
        m=re.search(r'export const bootVersionV1=(\d+);',open(path,encoding='utf8').read())
        if m:return int(m.group(1))
    return None
ref=load(f'{STORE}/origins/g1-server/attest.json') or {};want=code or ref.get('code','');boot=pinned_boot()
workers=sorted(os.path.basename(os.path.dirname(p)) for p in glob.glob(f'{STORE}/origins/g1-m*/attest.json'))
if only:workers=[w for w in workers if w in only]
peers={os.path.basename(os.path.dirname(p)):(load(p) or {}) for p in glob.glob(f'{STORE}/origins/g1-m*/attest.json')}
def check(origin):
    a=load(f'{STORE}/origins/{origin}/attest.json') or {};r=load(f'{STORE}/origins/{origin}/retired.json') or {};g=gate(origin);miss=[]
    def need(flag,name,detail=''):
        if not flag:miss.append(name+(f'({detail})' if detail else ''))
        return 'ok' if flag else '--'
    def lags(k,v):
        w=(a.get('cursors') or {}).get(k) or {}
        return (w.get('segment',-1),w.get('bytes',-1))<(v.get('segment',0),v.get('bytes',0))
    behind=sum(1 for k,v in (ref.get('cursors') or {}).items() if k!=origin and lags(k,v))
    rows='manifestRows' in a and 'manifestRows' in ref;digest_a=a.get('manifestDigest') if rows else a.get('manifest');digest_r=ref.get('manifestDigest') if rows else ref.get('manifest')
    unexplained=(a.get('unappliable') or {}).get('count',0)
    basis=a.get('manifestBasis')
    C=need(bool(a.get('code','')) and a['code'].startswith(want),'code',(a.get('code') or 'none')[:8])
    heads_a,heads_r=a.get('manifestHeads'),ref.get('manifestHeads');heads_ok=heads_a is None or heads_r is None or heads_a==heads_r or any(p!=origin and peer.get('manifestDigest')==a.get('manifestDigest') and peer.get('manifestRows')==a.get('manifestRows') for p,peer in peers.items())
    def fold(x):
        j=x.get('manifestJudged')
        return None if j is None or 'manifestDigest' not in x else ((x.get('manifestRows') or 0)+j['missing']-j['extra'],'%016x'%(int(x['manifestDigest'],16)^int(j['digest'],16)))
    fold_a,fold_r=fold(a),fold(ref);fold_ok=fold_a is not None and fold_a==fold_r
    M=need(behind==0 and digest_a is not None and (fold_ok or digest_a==digest_r or rows and (abs((a.get('manifestRows') or 0)-ref.get('manifestRows',0))<=10) and any(p!=origin and (peer.get('manifestRows'),peer.get('manifestDigest'))==(a.get('manifestRows'),digest_a) for p,peer in peers.items())) and (fold_ok or not rows or abs((a.get('manifestRows') or 0)-ref.get('manifestRows',0))<=10) and unexplained==0 and basis=='journal' and heads_ok,'manifest',f'{behind} cursors differ' if behind else ('no digest' if digest_a is None else 'digest differs' if digest_a!=digest_r and not ref.get('manifestExplained') else f'basis {basis}, needs journal' if basis!='journal' else 'heads differ' if not heads_ok else f'{unexplained} unexplained'))
    F=need(a.get('expected') is not None and a.get('files')==a.get('expected'),'files',f"{a.get('files')} of {a.get('expected')}")
    q=a.get('queue') or {};qopen=q.get('open',q.get('incoming'))
    I=need(qopen==0,'incoming' if 'open' not in q else 'open',f"{qopen} (all {q.get('incoming')})")
    S=need(a.get('sync') is True,'sync')
    disk=(g or {}).get('disk') or {}
    free=None if g is None else (disk.get('freeBytes') or g.get('diskFreeBytes') or 0)/2**30
    floor=None if disk.get('floorBytes') is None else disk['floorBytes']/2**30
    vol=None if g is None else (g.get('disk') or {}).get('volumeBytes');files=a.get('expected')
    peak=None if files is None else 1.7*max(1.0,files/450000)
    hardmark=None if not vol else min(15.0,max(0.25,int(vol/2**30*0.06/0.25)*0.25));softmark=None if not vol else min(25.0,max(0.25,int(vol/2**30*0.12/0.25)*0.25))
    level='unknown' if free is None or hardmark is None else 'hard' if free<hardmark else 'soft' if free<softmark else 'ok'
    need_gib=None if peak is None else peak+margin
    if free is None or need_gib is None:D=need(False,'disk','no gate' if g is None else 'unknown: no file count')
    elif free<need_gib:D=need(False,'disk',f'{free:.1f} GiB < refold peak {peak:.1f} + margin {margin:.1f}')
    elif floor is not None and free<floor:D=need(False,'disk',f'{free:.1f} GiB < gate floor {floor:.1f} (warden level {level})')
    elif floor is None:
        D='??';miss.append(f'disk(unknown: {free:.1f} GiB covers refold peak {peak:.1f} + margin {margin:.1f}; no gate floor in status; warden level {level})')
    else:D='ok'
    B=need(g is not None and boot is not None and (g.get('bootVersion') or 0)>=boot,'boot','no gate' if g is None else f"{g.get('bootVersion')} < {boot}")
    bad=[k for k,v in (('failures',a.get('failures')),('blocked',(g or {}).get('blocked')),('stall',((g or {}).get('boot') or {}).get('stall')),('publishCode<2',a.get('publishCode',0)<2 or None)) if v]
    N=need(not bad,'findings',','.join(bad))
    age=round(time.time()-a.get('wallMs',0)/1000)
    activity=load(f'{STORE}/origins/{origin}/activity.json') or {}
    evidence={'attestation':{'wallMs':a.get('wallMs',0),'incoming':(a.get('queue') or {}).get('incoming'),'publishCode':a.get('publishCode'),'sync':a.get('sync'),'expected':a.get('expected'),'daemonDigest':a.get('daemonDigest'),'stage':'rebaseline' if (g or {}).get('rebaselining') else activity.get('stage')},'head':{'expected':ref.get('expected'),'daemonDigest':ref.get('daemonDigest')},'nowMs':int(time.time()*1000)}
    verdict=json.loads(subprocess.run([BUN,VERDICT],input=json.dumps(evidence),capture_output=True,text=True,check=True).stdout)
    need(verdict['reason'] in ('ok','not-retired','no-auto-lift','cooldown','publish-code','incoming','sync'),verdict['reason'],verdict['text']['en']+' / '+verdict['text']['de'])
    return f"{origin} {'R' if r.get('retired') else 'A'} code={C} manifest={M} files={F} incoming={I} sync={S} disk={D} boot={B} findings={N} attest-age={age}s"+(' | missing: '+', '.join(miss) if miss else ' | ALL MET')
with ThreadPoolExecutor(6) as pool:
    for line in pool.map(check,workers):print(line)
