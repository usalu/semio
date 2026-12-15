import sys
B="✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/"
L=".cache/f/lost/"
def line(path,key):
    return next(l for l in open(path,encoding="utf-8").read().split("\n") if key in l)
e=B+"🧬️mutations/⚙️evaluate/🟦️.ts";el=L+"1797284274291-000000-g1-m03/"+e
s=open(e,encoding="utf-8").read();old=line(e,'if("ChangeLinkPath" in mutation)');new=line(el,'if("ChangeLinkPath" in mutation)')
if "original" in old: print("evaluate already fixed")
else: s=s.replace(old,new,1);open(e,"w",encoding="utf-8").write(s);print("evaluate fixed")
d=B+"🔺️diff/🧮️diff-apply-and-algebra/🟦️.ts";dl=L+"1797284273798-000000-g1-m03/"+d
s=open(d,encoding="utf-8").read()
old="    const link = sparse(row, { path: patch.path, width: patch.width, height: patch.height, dpi: patch.dpi });\n"
new='    const link = sparse(row, { path: patch.path, hash: patch.hash, width: patch.width, height: patch.height, dpi: patch.dpi });\n    if (own(patch,"state")) link.state = patch.state ?? null;\n'
if s.count(old)!=1: sys.exit("diff anchor count %d"%s.count(old))
open(d,"w",encoding="utf-8").write(s.replace(old,new));print("diff fixed")
