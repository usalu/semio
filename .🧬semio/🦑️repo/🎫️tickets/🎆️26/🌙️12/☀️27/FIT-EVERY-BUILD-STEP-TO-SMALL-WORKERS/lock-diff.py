"""Compares two Cargo.lock files package by package: lockdiff2.py <old> <new>."""
import re,sys
def rd(p):
    o={}
    for b in open(p,encoding='utf8').read().split('[[package]]')[1:]:
        g=lambda k:(re.search(r'^'+k+r' = "([^"]+)"',b,re.M) or [None,None])[1];d=re.search(r'^dependencies = \[(.*?)^\]',b,re.M|re.S)
        o[(g('name'),g('version'),g('source'))]=(g('checksum'),tuple(re.findall(r'"([^"]+)"',d[1])) if d else ())
    return o
a,b=rd(sys.argv[1]),rd(sys.argv[2]);ext=0
for k in sorted(set(b)-set(a),key=str):print('+',k);ext+=k[2] is not None
for k in sorted(set(a)-set(b),key=str):print('-',k);ext+=k[2] is not None
for k in sorted(set(a)&set(b),key=str):
    if a[k]!=b[k]:print('~',k[0],k[1],'+',sorted(set(b[k][1])-set(a[k][1])),'-',sorted(set(a[k][1])-set(b[k][1])),'CHECKSUM' if a[k][0]!=b[k][0] else '');ext+=k[2] is not None
print('packages',len(a),'->',len(b),'EXTERNAL changes',ext)
