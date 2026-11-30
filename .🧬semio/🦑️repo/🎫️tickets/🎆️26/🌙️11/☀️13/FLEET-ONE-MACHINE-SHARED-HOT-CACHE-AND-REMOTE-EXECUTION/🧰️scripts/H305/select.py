"""usage: select.py <all-list> <map> <select-patterns>: prints the proof test files whose original member path contains one of the patterns"""
import sys
allf=[l.strip() for l in open(sys.argv[1]) if l.strip()]
pats=[l.strip() for l in open(sys.argv[3]) if l.strip()]
for line in open(sys.argv[2]):
    tid,_,rel=line.strip().partition(" ")
    if any(any(x in rel for x in p.split("|")) for p in pats):
        for f in allf:
            if f.endswith("/"+tid+"/test.ts"): print(f)
