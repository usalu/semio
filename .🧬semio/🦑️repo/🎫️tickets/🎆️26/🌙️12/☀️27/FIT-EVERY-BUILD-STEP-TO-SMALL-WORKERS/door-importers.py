#!/usr/bin/env python3
"""🧾 For each door named by a run of `import-knot-doors-by-booking.py` (its output is the argument): every script of the repository that imports the file, how (code, lazy, types only), how many are tests, and which of them, the file itself included, are contract files, native inputs, in the digest of the sync service or held (🤝️shared-worktree). Reads only; needs 🗑️generated/sync-digest-now.txt from `sync-digest.ts`; run from the repository root."""
import collections,os,re,sys
here=os.path.dirname(os.path.abspath(__file__))+"/";M="🧰️framework/🛍️products/🦑️repo/🔨️modules/"
names=re.findall(r"^door \d+ \(.*?\): (.+)$",open(sys.argv[1]).read(),re.M);doors=[next(p for p in(n,M+n,"🧰️framework/🔨️modules/"+n) if os.path.isfile(p)) for n in names]
digest=set(open(here+"🗑️generated/sync-digest-now.txt").read().split("\n"));contract=set(open(here+"contract-files.txt").read().split("\n"))-{""}
take=re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"');native=set();hit=collections.defaultdict(dict);skip={"node_modules","target","dist",".cache","🗑️generated",".git"}
imp=re.compile(r'''(?:import|export)\s*(type\b)?([^;"']*?)\bfrom\s*["'](\.{1,2}/[^"'\n]+)["']|(typeof\s+)?import\s*\(\s*["'](\.{1,2}/[^"'\n]+)["']''')
for top in("🧰️framework","✏️s","🌎️hub",".storybook"):
    for d,ds,fs in os.walk(top):
        ds[:]=[x for x in ds if x not in skip]
        for f in fs:
            p=os.path.join(d,f)
            if f.endswith(".rs") and "🦑️repo" in p: native|={os.path.normpath(os.path.join(d,x)) for x in take.findall(open(p,errors="ignore").read())}
            if not f.endswith((".ts",".tsx",".mts")): continue
            t=re.sub(r"/\*.*?\*/","",open(p,errors="ignore").read(),flags=re.S)
            for m in imp.finditer(t):
                q=os.path.normpath(os.path.join(d,m[3] or m[5]))
                if q in doors:
                    k="types" if m[1] or m[4] or(m[2] and all(x.strip().startswith("type ") for x in m[2].strip(" {}\n").split(",") if x.strip())) else "lazy" if m[5] else "code"
                    hit[q][p]="code" if "code" in(k,hit[q].get(p)) else "lazy" if "lazy" in(k,hit[q].get(p)) else "types"
print("file | importers | tests | code/lazy/types | contract | native | in the sync digest | shared worktree")
for n,q in zip(names,doors):
    h=hit[q];every=[q,*h];c=collections.Counter(h.values())
    print(n,"|",len(h),"|",sum("🧪️tests" in p or ".test." in p for p in h),"|",f"{c['code']}/{c['lazy']}/{c['types']}","|",sum(p in contract for p in every),"|",sum(p in native for p in every),"|",sum(p in digest for p in every),"(itself)" if q in digest else "","|",sum("🤝️shared-worktree" in p and "🧪️tests" not in p for p in every))
