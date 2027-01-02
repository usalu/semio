"""🧷️ For every missing file that exists in more than one text (🗑️generated/how-often-written.tsv): who sent the text of the naming file that is on live now, and does that person's Mac hold one of the texts? Then theirs is the one written for it. Writes 🗑️generated/whose-data-fits.tsv. Reads only the lists and the journals of ten days. Usage, from the checkout root: python3 -I whose-data-fits.py"""
import collections,glob,hashlib,json,os,time
T=os.path.dirname(os.path.abspath(__file__))+'/🗑️generated/';N=collections.defaultdict(set)
for f in glob.glob(os.path.expanduser('~/.local/share/semio/own-texts-record/*-named-by-live.tsv')):
    for l in open(f,encoding='utf8'):
        r=l.rstrip('\n').split('\t')
        if len(r)>4:N[r[0]].add(r[4])
D={}
for l in open(T+'how-often-written.tsv',encoding='utf8'):
    r=l.rstrip('\n').split('\t');D[r[1]]=(int(r[0]),{x.split(' ')[0]:x.split(' ',1)[1] for x in r[2:]})
W={n for p in D if D[p][0]>1 for n in N[p] if os.path.isfile(n)};live={n:hashlib.sha256(open(n,'rb').read()).hexdigest() for n in W};S={}
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    if os.path.getmtime(f)<time.time()-10*86400:continue
    for l in open(f,encoding='utf8',errors='replace'):
        if '"put"' not in l:continue
        try:x=json.loads(l)
        except ValueError:continue
        if live.get(x.get('path'))==x.get('sha256') and x['path'] in live:S[x['path']]=min(S.get(x['path'],('~',)),(x['hlc'],x['hlc'].split('-',2)[2]))
C=collections.Counter();out=[]
for p,(n,h) in D.items():
    if n<2:continue
    who={S[x][1][3:] for x in N[p] if x in S};fit=who&set(h);k='one person sent the test and has its data' if len(who)==1 and fit else 'its sender has no such file' if who and not fit else 'more than one naming file, several senders' if len(who)>1 else 'sender not found in ten days';C[k]+=1;out.append('\t'.join([k,p,','.join(sorted(who)),','.join(f'{m} {v}' for m,v in h.items())]))
open(T+'whose-data-fits.tsv','w',encoding='utf8').write('\n'.join(sorted(out))+'\n');print(time.strftime('%T'),sum(C.values()),dict(C));print(collections.Counter(o.split('\t')[2] for o in out if o.startswith('one person')))
