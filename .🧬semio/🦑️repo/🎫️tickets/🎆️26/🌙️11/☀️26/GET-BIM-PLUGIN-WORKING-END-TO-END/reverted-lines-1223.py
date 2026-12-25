import os,collections
S='/private/tmp/claude-501/s/947186304691/scratchpad'; R='/Users/ueli/Documents/semio/'; H=os.path.expanduser('~/.frz/')
eq={l.split('\t')[2] for l in open(S+'/window.txt').read().split('\n') if '\tTrue\t' in l}
rd=lambda p:[x.strip() for x in open(p,encoding='utf8',errors='ignore').read().replace('\r\n','\n').split('\n')] if os.path.isfile(p) else None
def miss(new,old,live):
    base=set(old or []); L=set(live)
    return [x for x in new if len(x)>12 and x not in base and x not in L]
print('== BIM: lines the carry-over added that live lacks now')
for lv in('lv0','lv1','lv2','lv'):
    for d,_,ns in os.walk(H+lv+'/b'):
        for n in ns:
            p=os.path.relpath(d+'/'+n,H+lv+'/b'); live=rd(R+p)
            if live is None: continue
            new=rd(d+'/'+n); m=miss(new,rd(H+lv+'/a/'+p),live); add=len(miss(new,rd(H+lv+'/a/'+p),[]))
            if m: print(lv,'RESET' if p in eq else 'edited',f'{len(m)}/{add}',p.split('✳️any/')[-1][-90:]); [print('      ',x[:130]) for x in m[:2]]
