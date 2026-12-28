"""🔁️ Runs every red test file of a stage run once more with live's own code (a stage that changes nothing the tests use) and says old or new per case. Usage: python3 -I reds-on-live.py <log of the stage run> <out log> [file to leave out by ending]..."""
import os,re,subprocess,sys,time
R='/Users/ueli/Documents/semio';S=os.path.expanduser('~/.local/share/semio/graph-fixture-stage')
def reds(log):
    t=open(log,encoding='utf8',errors='replace').read();o={}
    for x in re.split(r'^\[stage\] \(\d+/\d+\) ',t,flags=re.M)[1:]:
        p=x.split('\n')[0].strip();f=[re.sub(r' \[[\d.]+m?s\]$','',l[7:]) for l in x.split('\n') if l.startswith('(fail) ')];ok=re.findall(r'^ *(\d+) pass$',x,re.M);n=re.findall(r'^ *(\d+) fail$',x,re.M)
        n=int(n[-1]) if n else None;o[p]=([] if n==0 else f,int(ok[-1]) if ok else None,n)
    return o
a=reds(sys.argv[1]);files=[p for p,(f,ok,n) in a.items() if (f or ok is None or n is None) and os.path.exists(R+'/'+p) and not p.endswith(tuple(sys.argv[3:]) or ('\0',))]
print('red or without result:',len(files),flush=True)
if not files: sys.exit(0)
e={k:v for k,v in os.environ.items() if k!='SEMIO_CAS_ROOT'};e.update(SEMIO_REPO_SELF_REINSTALL='off',NO_COLOR='1')
again=[p for p in files if a[p][1] is None or a[p][2] is None];m=re.search(r'group-(1[a-z]?|2)\.log$',sys.argv[1])
if again and m:
    print('without result, again on the stage first:',len(again),flush=True);o=sys.argv[2].replace('.log','-again.log')
    subprocess.run(['repo','stage','test',os.path.expanduser(f'~/.local/share/semio/check-group-{m[1]}-stage'),'--language=en','--',*again],cwd=R,env=e,stdout=open(o,'w'),stderr=subprocess.STDOUT);c=reds(o)
    for p in again:
        a[p]=c.get(p,a[p]);print('  again',p[-70:],a[p][1],'pass',a[p][2],'fail',flush=True)
    files=[p for p in files if p not in again or a[p][0] or a[p][1] is None or a[p][2] is None]
subprocess.run(['repo','stage','test',S,'--language=en','--',*files],cwd=R,env=e,stdout=open(sys.argv[2],'w'),stderr=subprocess.STDOUT);b=reds(sys.argv[2])
for p in files:
    f,ok,n=a[p];g,ok2,n2=b.get(p,([],None,None));print(f"{p[-80:]} | stage {ok} pass {n} fail | live {ok2} pass {n2} fail")
    for c in f: print('   ','OLD' if c in g else ('no result on live' if n2 is None else 'ONLY WITH THE STAGE'),c[:150])
    for c in g:
        if c not in f: print('    only on live',c[:150])
print('reds-on-live done',time.strftime('%H:%M:%S'))
