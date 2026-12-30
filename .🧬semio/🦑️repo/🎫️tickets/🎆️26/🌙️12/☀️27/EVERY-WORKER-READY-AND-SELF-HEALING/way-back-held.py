"""⚠️ Do not land its stages without reading: it takes the newest journal entry for the version before, and on 649 of these files live had an older one; m08-answer.py takes live itself. ↩️ The way back for everything of our held list (`bring-<m>/c.json`, lock files of `x.json` too) that a machine puts over somebody's newer part, whatever base it names. Complements change-sets' way-back.py, which judges by the base and the time of writing. A put goes back to the newest version another machine had there before; a file the machine overwrote again itself, or live has already other text of, is only named. For cleanly merging files the merged text is written instead when git joins both without a clash.
Usage: way-back-held.py <m08> <since HH:MM or ms> [--build <n>] [--root <store> --live <folder>]   stages of at most 300 files: `<m>-held-back-<n>-<k>-stage`"""
import collections,glob,hashlib,json,os,subprocess,sys,time
a=sys.argv[1:];H=os.path.expanduser('~/.local/share/semio/');opt=lambda k,d:a[a.index(k)+1] if k in a else d
V=opt('--root','/Users/Shared/semio-store/v1/');W=opt('--live','/Users/ueli/Documents/semio/');m,since=a[0],a[1];since=int(since) if ':' not in since else int(time.mktime(time.strptime(time.strftime('%Y-%m-%d ')+since,'%Y-%m-%d %H:%M'))*1000)
U=H+'unsealed-2026-12-29/';L={e['path']:e for k in 'cx' for e in json.load(open(U+f'bring-{m}/{k}.json')) if e['live']};B={r['path']:r.get('base') for r in json.load(open(U+m+'.judged.json')) if r['path'] in L}
P={};O={}
for g in glob.glob(V+'origins/*/segments/*.jsonl'):
    if '/._' in g: continue
    o=g.split('/')[-3];mine=o=='g1-'+m
    if mine and os.path.getmtime(g)*1000<since: continue
    for l in open(g,errors='replace'):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p not in L: continue
        r=json.loads(l);t=(r['hlc'],r.get('sha256') if r['operation']=='put' else None)
        if mine:
            if int(r['hlc'][:13])>=since: P.setdefault(p,[]).append(t)
        else: O.setdefault(p,[]).append(t)
blob=lambda s:f'{V}blobs/{s[:2]}/{s}';sha=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest() if os.path.isfile(f) else None;c=collections.Counter();back=[]
for p,E in P.items():
    first,last=min(E),max(E);e=L[p]
    if last[1]!=e['sha256']: c['other text than on our list: read it']+=1;continue
    old=max([t for t in O.get(p,[]) if t[0]<first[0]],default=(None,None))[1] or e['live']
    if old==last[1]: c['the same text']+=1;continue
    if sha(W+p)!=last[1]: c['live has other text already']+=1;continue
    if not os.path.isfile(blob(old)): c['no stored text of the version before']+=1;continue
    x=open(blob(old),'rb').read();k='back'
    if e['reason'].startswith('merges cleanly, written after') and B.get(p) and os.path.isfile(blob(B[p])):
        g=subprocess.run(['git','merge-file','-p','-q',blob(old),blob(B[p]),blob(last[1]) if os.path.isfile(blob(last[1])) else e['text']],capture_output=True)
        if g.returncode==0 and g.stdout: x,k=g.stdout,'joined'
    c[k]+=1;back.append((p,x,last[1]))
print(time.strftime('%T'),m,'puts of held files',len(P),dict(c))
json.dump([p for p,_,_ in back],open(U+m+'-held-back.json' if '--root' not in a else os.path.dirname(W.rstrip('/'))+'/held-back.json','w'),ensure_ascii=False)
if '--build' in a:
    for k in range(0,len(back),300):
        s=H+f"{m}-held-back-{opt('--build','1')}-{k//300+1}-stage"
        if os.path.exists(s): sys.exit('exists already: '+s)
        for p,x,_ in back[k:k+300]: d=s+'/tree/'+p;os.makedirs(os.path.dirname(d),exist_ok=True);open(d,'wb').write(x)
        json.dump({"version":1,"id":os.path.basename(s),"lane":"agent","title":f"Newer parts back, over old texts of g1-{m}","bases":{p:t for p,_,t in back[k:k+300]},"deletes":[]},open(s+'/stage.json','w'),ensure_ascii=False,indent=1);print('stage',os.path.basename(s),len(back[k:k+300]))
