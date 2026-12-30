"""📮️ Tells the running sync program which files changed, through its own drop folder. Usage: python3 -I hint.py <name> <path…>"""
import os,sys
os.chdir('/Users/ueli/Documents/semio');n,P=sys.argv[1],sys.argv[2:];d='.cache/f/hints'
open(f'{d}/.main-{n}','w').write('\n'.join(P));os.replace(f'{d}/.main-{n}',f'{d}/main-{n}.hint');print(len(P),'hinted')
