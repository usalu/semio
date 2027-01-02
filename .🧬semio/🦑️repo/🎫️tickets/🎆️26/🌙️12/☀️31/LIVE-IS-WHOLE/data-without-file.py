"""📎️ Names the files that Rust sources on live take in with include!, include_str! or include_bytes! by a plain path and that live does not have. Tracked sources below the folders only; paths made with concat! or env! are not judged. Reads only. Usage, from the checkout root: python3 -I data-without-file.py <folder>…"""
import os,re,subprocess,sys
R=re.compile(r'\binclude(?:_str|_bytes)?!\s*\(\s*"((?:[^"\\]|\\.)+)"\s*,?\s*\)');n=0;out={}
fs=set()
for d in sys.argv[1:]:
    for r,ds,names in os.walk(d):
        ds[:]=[x for x in ds if x not in('target','node_modules','.cache')];fs|={r+'/'+f for f in names if f.endswith('.rs')}
for f in sorted(fs):
    t=re.sub(r'(?m)^\s*//.*$','',open(f,encoding='utf8',errors='replace').read())
    for q in R.findall(t):
        q=re.sub(r'\\u\{([0-9a-fA-F]+)\}',lambda m:chr(int(m[1],16)),q);n+=1;p=os.path.normpath(os.path.join(os.path.dirname(f),q))
        if not os.path.exists(p):out.setdefault(p,[]).append(f)
print(len(fs),'sources,',n,'taken in,',len(out),'absent')
for p,w in sorted(out.items()):print('  ',p,' <- ',w[0].split('/')[-2],'+'+str(len(w)-1) if len(w)>1 else '')
