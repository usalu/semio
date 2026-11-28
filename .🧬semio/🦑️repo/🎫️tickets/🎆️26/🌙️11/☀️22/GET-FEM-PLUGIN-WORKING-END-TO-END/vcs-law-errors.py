import sys,re
BS=chr(92)
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    if ': error' not in l: continue
    p=l.replace(BS,'/')
    m=re.search(r'/([^/]+[.]rs):(\d+:\d+): error(.*)$',p)
    if m: print(m.group(1),m.group(2),m.group(3)[:190])
