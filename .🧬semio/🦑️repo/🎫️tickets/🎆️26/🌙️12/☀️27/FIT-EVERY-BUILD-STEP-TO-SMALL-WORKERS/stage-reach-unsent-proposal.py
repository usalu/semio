#!/usr/bin/env python3
"""📮 Proposal for stage-reach.py (30 December 2026): warns when another machine holds a version of its own, unsent, of a file this stage changes. A landing cannot replace such a file there; the files beside it do arrive, and the tools of that machine may refuse the mixture (g1-m02, 22:12). It only warns; the exit code stays. The list comes from change-sets (unsent-by-path.py) and is as fresh as the saved copies: no hit is no proof.
To put in: the block from `U=` to the end of `unsent()` above `def test():`; in the loop over the stages, after the line of the graph version: `for x in unsent(p,H+n):print('      '+x)`; `test_unsent()` into `test()`. Usage here: stage-reach-unsent-proposal.py <stage>... | --test"""
import hashlib,json,os,sys,time
H=os.path.expanduser('~/.local/share/semio/')
U=os.path.expanduser('~/.local/share/semio/unsent-by-path.json')
def unsent(paths,stage,listing=None,now=None):
    """The lines to print: one with the count and the age of the list, then up to six files with their machines. A copy that already equals the stage's text is no hit."""
    day=lambda ms:time.strftime('%d.%m. %H:%M',time.localtime(ms/1000))
    if listing is None:
        try:listing=json.load(open(U,encoding='utf8'))
        except (OSError,ValueError):return ['held unsent by another machine: not known, the list is missing (unsent-by-path.py of change-sets makes it)']
    hits=[]
    for p in sorted(paths):
        try:mine=hashlib.sha256(open(os.path.join(stage,'tree',p),'rb').read()).hexdigest()
        except OSError:mine=None
        rows=[r for r in listing['paths'].get(p,[]) if r['sha256']!=mine]
        if rows:hits.append((p,rows))
    old=min(listing['copied'].items(),key=lambda x:x[1]) if listing['copied'] else None
    head=f"held unsent by another machine (no stop; look before landing, much of it is overtaken): {len(hits)}; list of {day(listing['madeAt'])}"+(f", oldest copy {old[0]} {day(old[1])}" if old else '')
    return [head]+['  '+', '.join(f"{r['machine']} {day(r['mtimeMs'])}" for r in rows)+'  '+p[-80:] for p,rows in hits[:6]]
def test_unsent():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        os.makedirs(d+'/tree/a');open(d+'/tree/a/x.ts','w').write('new');open(d+'/tree/a/y.ts','w').write('same')
        row=lambda m,t:{'machine':m,'sha256':hashlib.sha256(t.encode()).hexdigest(),'bytes':len(t),'mtimeMs':1798605224060}
        listing={'madeAt':1798666400000,'copied':{'g1-m05':1798578780000,'g1-m02':1798646460000},'paths':{'a/x.ts':[row('g1-m02','own'),row('g1-m08','new')],'a/y.ts':[row('g1-m08','same')],'b.ts':[row('g1-m03','other')]}}
        out=unsent({'a/x.ts','a/y.ts'},d,listing);assert len(out)==2 and ': 1; list of' in out[0] and 'g1-m05' in out[0] and 'g1-m02' in out[1] and 'g1-m08' not in out[1],out
        assert unsent({'c.ts'},d,listing)[0].count(': 0; list of')==1
if __name__=='__main__':
    if sys.argv[1:]==['--test']:test_unsent();print('passes');sys.exit()
    for n in sys.argv[1:]:
        t=H+n+'/tree';p={os.path.relpath(os.path.join(a,f),t) for a,_,fs in os.walk(t) for f in fs if not f.startswith('._')};print(n);[print('     ',x) for x in unsent(p,H+n)]
