"""🔎️ Prints the repository paths of relative TypeScript imports without a file. Usage: missing-imports.py <folder>…"""
import os,re,sys
out=set()
for base in sys.argv[1:]:
    for r,d,fs in os.walk(base):
        d[:]=[x for x in d if x!='node_modules' and '🧪️tests' not in x and 'generated' not in x and x not in('dist','target')]
        for f in fs:
            if f.endswith(('.ts','.tsx','.mts')):
                text=re.sub(r'/\*.*?\*/','',open(os.path.join(r,f),errors='replace').read(),flags=re.S)
                for s in re.findall(r'(?:from|import)\s*\(?\s*"(\.[^"]+\.(?:ts|tsx|mts|json))"',text):
                    q=os.path.normpath(os.path.join(r,s))
                    if not os.path.exists(q) and 'generated' not in q: out.add(q)
print('\n'.join(sorted(out)))
