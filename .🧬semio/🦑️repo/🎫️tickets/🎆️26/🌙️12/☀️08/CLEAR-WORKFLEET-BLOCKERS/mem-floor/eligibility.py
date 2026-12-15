#!/usr/bin/env python3
"""Draft simulation (not product code): ready-stage memory admission before and after a measured floor, on RCU's per-worker dump (result-rcu.md section 4) and on the real vm_stat text of this machine. usage: python3 -I eligibility.py"""
import os,re
HERE=os.path.dirname(os.path.abspath(__file__))
DUMP="""g1-m02 7053 7373
g1-m03 6790 7373
g1-m04 9754 7132
g1-m06 8672 7373
g1-m07 8190 7373
g1-m08 6848 7373
g1-m10 7042 7373
g1-m11 3449 7373
g1-m12 6935 7373
g1-m13 7057 7373
g1-m14 7556 7373
g1-m15 6834 7373
g1-m16 3822 7373
g1-m17 7981 7373
g1-m18 3074 7373
g1-m20 7839 7373"""
TOTAL=16384
NEW=dict(minimum=1024,share=600,ceiling=3000,warn=1000,critical=2500,swapOut=500,compressor=300)
def floor_new(total,signals=()):
    base=max(NEW["minimum"],total*NEW["share"]//10000)
    extra=sum(NEW[s]*total//10000 for s in signals)
    return base+extra
def ceiling_new(total):
    return total*NEW["ceiling"]//10000
rows=[l.split() for l in DUMP.splitlines()]
before=[(w,int(a),int(f),int(a)>=int(f)) for w,a,f in rows]
after=[(w,int(a),ceiling_new(TOTAL),int(a)>=ceiling_new(TOTAL)) for w,a,_ in rows]
print("worker avail before(need) ok  after(need) ok")
for b,a in zip(before,after):print(b[0],b[1],b[2],"yes" if b[3] else "no",a[2],"yes" if a[3] else "no")
print("eligible before",sum(b[3] for b in before),"after",sum(a[3] for a in after),"of",len(rows))
print("floor on a 16384 MB worker: normal",floor_new(TOTAL),"warn",floor_new(TOTAL,["warn"]),"critical",floor_new(TOTAL,["critical"]),"swap-out",floor_new(TOTAL,["swapOut"]))
text=open(os.path.join(HERE,"vm_stat.sample.txt"),encoding="utf8").read()
page=int(re.search(r"page size of (\d+) bytes",text).group(1))
pages=lambda k:int(re.search(r"^"+re.escape(k)+r":\s+(\d+)\.",text,re.M).group(1))
cooling=pages("Pages inactive")+pages("Pages speculative")
cache=pages("File-backed pages")+pages("Pages purgeable") if re.search(r"^File-backed pages:",text,re.M) else 0
avail=(pages("Pages free")+max(cooling,cache))*page//1048576
print("this machine (32768 MB): free pages only",pages("Pages free")*page//1048576,"MB; available as the sampler counts it",avail,"MB; a 45% floor would be",32768*45//100,"MB; the measured floor is",floor_new(32768))
