"""🔀️ Swaps two of our OWN waiting steps in the hub queue: each script starts the other one's text; nobody else's place changes. Usage: swap-places.py <early>.sh <late>.sh"""
import os,shutil,sys
a,b=sys.argv[1:3];sh=lambda f:'zsh' if 'zsh' in open(f).readline() else 'sh'
for f in(a,b): assert not os.path.exists(f[:-3]+'-own.sh'),f+' was swapped already'
for f in(a,b): shutil.copyfile(f,f[:-3]+'-own.sh')
for f,g in((a,b),(b,a)):
    s=sh(g[:-3]+'-own.sh');open(f+'.new','w').write(f'#!/bin/{sh(f)}\n# Place swapped on 29 December: runs {g}.\necho "[swap] this log holds {g}"\nexec {s} "$(cd "$(dirname "$0")" && pwd)/{g[:-3]}-own.sh"\n');os.replace(f+'.new',f)
print(a,'<->',b)
