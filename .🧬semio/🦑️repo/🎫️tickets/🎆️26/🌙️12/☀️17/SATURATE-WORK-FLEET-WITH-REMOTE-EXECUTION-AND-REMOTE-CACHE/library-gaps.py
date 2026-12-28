"""🕳️ Lists relative imports of the repo library, the process module and the dev module whose target is not on live, for files changed in the last hours (argument, default 3). Example texts in tests are left out by name.
Usage, from the checkout root: python3 -I library-gaps.py [hours]"""
import os,re,sys,time
t0=time.time()-float(sys.argv[1] if len(sys.argv)>1 else 3)*3600;n=k=0
skip=re.compile(r'^\./(x|a|b|module|three|s|data|d/|💽️statfs|\$)|^\.\./(e/|\.\./outside|\.\./shared/x)')
pattern=re.compile(r'''(?m)^\s*(?:import|export)\b[^;'"]*?(?:from\s*)?["'](\.{1,2}/[^"'\n]+)["']|import\(\s*["'](\.{1,2}/[^"'\n]+)["']''')
for root in ('🧰️framework/🛍️products/🦑️repo','🧰️framework/🔨️modules/🏃️process','🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev'):
    for d,ds,fs in os.walk(root):
        ds[:]=[x for x in ds if x not in('node_modules','dist','target','🤖️generated')]
        for f in fs:
            p=d+'/'+f
            if not f.endswith(('.ts','.tsx','.mjs')) or os.stat(p).st_mtime<t0: continue
            n+=1
            for x in pattern.finditer(open(p,encoding='utf8',errors='replace').read()):
                s=x.group(1) or x.group(2)
                if not skip.search(s) and 'graphDeclarationV1(' not in x.group(0) and not (d.endswith('🕸️graph/📁️workspace') and s=='../🔣️policy.json') and not os.path.exists(os.path.normpath(d+'/'+s)): k+=1;print(time.strftime('%T',time.localtime(os.stat(p).st_mtime)),p,'->',s)
print(n,'files checked,',k,'gaps');sys.exit(1 if k else 0)
