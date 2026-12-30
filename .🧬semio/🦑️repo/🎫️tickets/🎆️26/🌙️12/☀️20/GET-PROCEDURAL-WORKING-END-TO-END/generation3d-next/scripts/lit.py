import os,re
for root,_,fs in os.walk('.'):
    for f in fs:
        if not f.endswith('.rs'): continue
        p=os.path.join(root,f); s=open(p,errors='replace').read()
        for m in re.finditer(r'\bGeneration2dSnapshot\s*\{',s):
            pre=s[max(0,m.start()-30):m.start()]
            if re.search(r'(struct|impl|for|->|enum)\s*$',pre.rstrip()+' ') or re.search(r'(struct|impl|for|->)\s+$',pre): continue
            d=1;i=m.end()
            while i<len(s) and d:
                d+={'{':1,'}':-1}.get(s[i],0); i+=1
            body=s[m.end():i-1]
            if 'length_unit' not in body and '..' not in body and 'host_snapshot' in body:
                print(p, s[:m.start()].count('\n')+1)
