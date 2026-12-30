"""📋 One line per test file of a `repo stage test` log: green, red with its cases, or "NO RESULT" when the file never reported (did not load, was refused, was ended). Usage: python3 -I read-run.py <log> ; exit 0 only when every file is green."""
import re,sys
f=None;rows=[]
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    m=re.match(r'\[stage\] \((\d+)/(\d+)\) (.*)',l)
    if m:f=[m[1]+'/'+m[2],m[3].split('🔨️modules/')[-1].strip()[-88:],None,None,[]];rows.append(f);total=int(m[2])
    elif f:
        m=re.match(r'\s*(\d+) (pass|fail)\s*$',l)
        if m:f[2 if m[2]=='pass' else 3]=int(m[1])
        elif l.startswith('(fail)') or 'Unhandled error between tests' in l or 'Cannot find module' in l or 'without any test result' in l:f[4].append(l.strip()[:230])
bad=0
for n,p,a,b,c in rows:
    s='NO RESULT' if a is None or b is None else 'green' if b==0 and not any('Unhandled' in x for x in c) else 'RED';bad+=s!='green';print(n,s,a,b,p)
    if s!='green':[print('      ',x) for x in dict.fromkeys(c)]
if not rows or len(rows)<total:print('NOT all files reached:',len(rows));bad+=1
sys.exit(1 if bad else 0)
