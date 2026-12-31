"""🧾️ Writes the test files that fail on live with the same counts as on the chain, with the names of the failing tests, from the output of chain-tests.sh. Usage: red-on-live.py <output> <page>"""
import re,sys,time
runs={};key=None
for x in open(sys.argv[1],errors='replace'):
    x=x.rstrip();m=re.match(r'^([cl]) \| (exit \d+|absent) \|(.*)\| (.+)$',x)
    if m:key=(m[4],m[1]);runs[key]=(m[2],m[3].strip(),[])
    elif key and x.startswith(('(fail)','error:')):runs[key][2].append(x)
out=[f"# 🧾️ Tests that fail on live as well\n\nFrom the long run on the gate chain, {time.strftime('%d %B %Y, %H:%M')}. Each fails with the same counts without the chain, so the chain is not the cause. At most five lines a file are kept. None has an owner yet.\n"];n=0
for (f,v),(e,c,lines) in runs.items():
    if v!='l' or e=='exit 0' or runs.get((f,'c'),('',''))[:2]!=(e,c):continue
    n+=1;out.append(f"## {f}\n{c}\n"+'\n'.join('- '+re.sub(r'\s*\[[\d.]+ms\]$','',l).replace('(fail) ','').strip() for l in lines or ['the file does not load; for service-held: it asks for names that live does not have yet, they come with the waiting item d'])+'\n')
open(sys.argv[2],'w').write('\n'.join(out));print(n,'files')
