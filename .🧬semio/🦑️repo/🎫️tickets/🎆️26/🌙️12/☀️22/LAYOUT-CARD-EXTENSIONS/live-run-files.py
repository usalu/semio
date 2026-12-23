"""📍 Lists the sources of a clone that the errors of a cargo log name, relative to the clone: live-run-files.py <log> <clone>."""
import os,re,sys
t=open(sys.argv[1],errors='replace').read();r=sys.argv[2];o=[]
for b in re.split(r'\n(?=error|warning)',t):
    if not b.startswith('error'):continue
    for p in re.findall(r'--> ([^\n]+?):\d+:\d+',b)+re.findall(r"(?:find file|read) `([^`]+)`",b):
        q=os.path.normpath(p if p.startswith('/') else os.path.join(r,'✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout',p))
        if q.startswith(r+'/') and q[len(r)+1:] not in o:o.append(q[len(r)+1:])
print('\n'.join(o))
