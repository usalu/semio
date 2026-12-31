"""⚖️ Before and after one moment on one machine: files waiting for git's history, send time of a round, whole round, minutes behind (median, smallest, largest). Reads the ten-minute counts of waiting-for-history.py and the recorder's behind-live table. Usage: m03-before-after.py <m03> <HH:MM> <count log> [minutes=60]"""
import re,statistics as s,sys
m,at,log=sys.argv[1:4];span=int(sys.argv[4]) if len(sys.argv)>4 else 60
mi=lambda t:int(t[:2])*60+int(t[3:5]);T=mi(at)
C=[(mi(a),int(b),float(c)) for a,b,c in re.findall(r'^(\d\d:\d\d):\d\d (\d+) waiting for history \| publish ([\d.]+)',open(log).read(),re.M)]
B=[(mi(r[0].split()[1]),r) for r in (l.rstrip('\n').split('\t') for l in open('behind-live-2026-12-31.tsv')) if len(r)>7 and r[1]==m and r[0][:2]=='31']
num=lambda x:float(x) if re.fullmatch(r'-?[\d.]+',x) else None
def show(v,d=0):
    v=[x for x in v if x is not None]
    return f"{s.median(v):.{d}f} ({min(v):.{d}f} to {max(v):.{d}f}, {len(v)} readings)" if v else 'no reading'
for name,lo,hi in(('before',T-span,T),('after',T,T+span)):
    c=[x for x in C if lo<=x[0]<hi];b=[r for t,r in B if lo<=t<hi]
    print(name,at,'| waiting',show([x[1] for x in c]),'| sending s',show([x[2] for x in c]),'| round s',show([num(r[6]) for r in b]),'| minutes behind',show([num(r[7]) for r in b],1))
