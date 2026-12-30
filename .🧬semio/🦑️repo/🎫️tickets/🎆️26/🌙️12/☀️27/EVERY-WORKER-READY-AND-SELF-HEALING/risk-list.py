"""🗂️ Builds `<m>-risk.tsv` for way-back.py anew from the judged list of the machine: every unsent text of a path that live has or had, its state, and whether it was written before live's version came. The old list is kept beside it. Usage: risk-list.py <m08>"""
import collections,json,os,shutil,sys,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');m=sys.argv[1];j=json.load(open(U+m+'.judged.json'));f=lambda t:time.strftime('%d. %H:%M',time.localtime(t/1000));C=collections.Counter();best={}
for r in (j if isinstance(j,list) else j.get('rows') or list(j.values())):
    if r['state'] in('new','equal-now','text-missing'): C['left out: '+r['state']]+=1;continue
    h=r.get('liveHlc');w=int(r['mtimeMs']);t='no other journal entry' if not h else 'WRITTEN BEFORE live\'s version' if w<int(h[:13]) else 'written after live\'s version'
    if r['path'] not in best or best[r['path']][0]<w: best[r['path']]=(w,'\t'.join((r['path'],r['sha256'],r.get('live') or '-',r['state'],t+(' '+f(w)+' / '+f(int(h[:13])) if h else ''))))
for v in best.values(): c=v[1].split('\t');C[c[3]+' | '+c[4][:22]]+=1
o=U+m+'-risk.tsv'
if os.path.exists(o): shutil.copy2(o,U+m+'-risk.before-'+time.strftime('%H%M')+'.tsv')
open(o+'.part','w').write('path\t'+m+'_sha256\tlive_sha256\tstate\ttime\n'+''.join(v[1]+'\n' for _,v in sorted(best.items())));os.replace(o+'.part',o);print(time.strftime('%T'),len(best),'rows');[print('  ',v,k) for k,v in C.most_common()]
