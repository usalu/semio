"""🔒️ Lays lock files that Cargo wrote as one held stage, by the coordinating session's rule of 2 January 2027, 04:30: against live's present lock only packages of ours may come, no foreign package comes, goes or changes, and no line is taken away; otherwise nothing is laid and the difference is said. Usage, from the checkout root: python3 -I lay-locks.py <stage without -stage, ending in -lock or -locks> <title> <set.json: path → written lock> [--anew]"""
import json,os,re,subprocess,sys
D=os.path.dirname(os.path.abspath(__file__));name,title,sj=sys.argv[1:4]
if not name.endswith(('-lock','-locks')):sys.exit('the name ends in -lock or -locks')
def P(f):
    o={}
    for b in open(f,encoding='utf8').read().split('[[package]]')[1:]:
        g=lambda k:(re.search('^'+k+r' = "([^"]+)"',b,re.M) or [0,None])[1];o[g('name'),g('version'),g('source'),g('checksum')]=set(re.findall(r'^ "([^"]+)"',b,re.M))
    return o
bad=0
for p,f in json.load(open(sj,encoding='utf8')).items():
    if os.path.basename(p)!='Cargo.lock':sys.exit('not a lock: '+p)
    a,b=P(p),P(f);come=[k for k in b if k not in a];go=[k for k in a if k not in b];less={k[0]:sorted(a[k]-b[k]) for k in a if k in b and a[k]-b[k]};wrong=[k[:2] for k in come+go if k[2]]+[k[:2] for k in go]+list(less.items());bad+=bool(wrong)
    print('WRONG' if wrong else 'right',p[-90:],'| crates of ours new',[k[0] for k in come if not k[2]],'| lines new',sum(len(b[k]-a[k]) for k in b if k in a),'|',wrong[:6] or '')
if bad:sys.exit('nothing laid')
sys.exit(subprocess.run([sys.executable,'-I',D+'/lay-set.py',name,title,sj,*sys.argv[4:]]).returncode)
