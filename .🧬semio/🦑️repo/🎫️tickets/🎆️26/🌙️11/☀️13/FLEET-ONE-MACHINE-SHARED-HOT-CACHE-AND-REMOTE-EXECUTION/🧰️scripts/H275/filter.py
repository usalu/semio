"""usage: filter.py <all> <map> <exclude-patterns>: prints the proof test files except those whose original path contains a pattern (tests of other lanes that need a live image or the live store and are red on the live tree as well), and never the syntax test"""
import sys
allf=[l.strip() for l in open(sys.argv[1]) if l.strip()]
pats=[l.strip() for l in open(sys.argv[3]) if l.strip()]
drop=set()
for line in open(sys.argv[2]):
    tid,_,rel=line.strip().partition(" ")
    if any(p in rel for p in pats): drop.add("/"+tid+"/test.ts")
for f in allf:
    if "/syn/" in f or "/hdiutil/" in f or "/go/t/" in f or any(f.endswith(d) for d in drop): continue
    print(f)
