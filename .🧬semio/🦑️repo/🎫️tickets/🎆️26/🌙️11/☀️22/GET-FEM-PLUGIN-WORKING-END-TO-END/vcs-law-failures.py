import sys,re
BS=chr(92)
t=open(sys.argv[1],encoding='utf8',errors='replace').read().replace(BS,'/')
m=re.search(r'test result: (.*)',t)
print([l for l in t.split('\n') if l.startswith('test result')])
i=t.find('failures:\n\n---- ')
if i<0: sys.exit()
seg=t[i:t.index('failures:\n    ',i)]
seg=re.sub(r'🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/🧪️tests/🥣️companion/📦️packages/🦀️rust/(\.\./)*','',seg)
print(seg[:int(sys.argv[2]) if len(sys.argv)>2 else 8000])
