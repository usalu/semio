"""📋️ One line per silent machine: when its unsent files were last copied to the hub, by whom, and what was not. From the files on the hub only. Writes `copies-per-machine.md`."""
import glob,json,os,time
S=os.path.expanduser('~/.local/share/semio/');U=S+'unsealed-2026-12-29/';f=lambda t:time.strftime('%H:%M',time.localtime(t));L={}
if os.path.exists(U+'last-copy.tsv'):
    for l in open(U+'last-copy.tsv'):
        c=l.rstrip('\n').split('\t')
        if len(c)>5: L[c[0]]=c
o=['# 📋️ Unsent work: when was each machine last copied to the hub?','',f'29 December 2026, written {time.strftime("%H:%M")} by `copies-table.py`. Files up to 1 MB. "Whole look" = the last copy that went through all folders (time at which its listing ended). "Quick copy" = only folders with recent unsent work, their parents and new folders below; a first edit in any other folder waits for the next whole look. **For the people on these machines:** if you start work in a folder you have not touched for some days, that file is copied only by the next whole look; keep a second copy of important work outside the semio folder until then.','','| Machine | Whole look | by | Quick copy (start) | new texts | not copied | from now on |','|---|---|---|---|---|---|---|']
for m in 'm22 m08 m02 m01 m03 m06 m11 m12 m15 m17 m20 m18 m13'.split():
    e=U+'g1-'+m+'.edits.json';w='-';b='-'
    if os.path.exists(e): w,b=f(os.path.getmtime(U+'g1-'+m+'.listing.json')),'change-sets'
    else:
        g=[x for x in glob.glob(S+m+'-listing-*/walk-whole.json')+glob.glob(S+m+'*listing*.json') if 'hot' not in x and time.strftime('%d',time.localtime(os.path.getmtime(x)))=='29']
        if g: w,b=f(max(map(os.path.getmtime,g))),'worker-readiness'
    c=L.get(m);n=f'{int(c[4])} refused, {int(c[5])} above 1 MB' if c else '-'
    o.append(f"| {m} | {w} | {b} | {c[1][11:16] if c else 'not yet'} | {c[3] if c else '-'} | {n} | {'every hour, worker-readiness' if m in('m22','m08','m02') else 'at its first answer, worker-readiness (host down)' if m=='m13' else 'worker-readiness'} |")
open(os.path.dirname(os.path.abspath(__file__))+'/copies-per-machine.md','w').write('\n'.join(o)+'\n');print('\n'.join(o[4:]))
