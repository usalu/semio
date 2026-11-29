import os,re,sys
root,pat=sys.argv[1],sys.argv[2];w=int(sys.argv[3]) if len(sys.argv)>3 else 150
rx=re.compile(pat)
for d,ds,fs in os.walk(root):
    if 'tests' in d.split(os.sep) or '🧪️tests' in d:continue
    for f in fs:
        if not f.endswith(('.mjs','.ts','.mts','.json')):continue
        p=os.path.join(d,f)
        try:s=open(p,encoding='utf8').read()
        except:continue
        for m in rx.finditer(s):
            ln=s.count('\n',0,m.start())+1
            print(p.replace(root,'.')+':'+str(ln)+': '+s[max(0,m.start()-w):m.end()+w].replace('\n',' '))
