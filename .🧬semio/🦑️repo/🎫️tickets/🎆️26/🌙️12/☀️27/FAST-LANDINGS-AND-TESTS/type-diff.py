"""⚖️ Compares the type errors of a stage typecheck log with the known live ones (file, code and message, counted, without line). Usage: python3 -I type-diff.py <log>"""
import collections,re,sys
def rows(f): return [(a,b,c.strip()[:200],l) for a,l,b,c in sorted(set(re.findall(r'^(\S+?)\((\d+,\d+)\): (error TS\d+): (.*)$',open(f,encoding='utf8',errors='replace').read(),re.M)))]
left=collections.Counter(r[:3] for r in rows('🗑️generated/typecheck-baseline.log'));all_=rows(sys.argv[1]);new=[]
for r in all_:
    if left[r[:3]]>0: left[r[:3]]-=1
    else: new.append(r)
print(len(all_),'errors,',len(all_)-len(new),'known on live,',len(new),'others')
for f,c,m,l in new: print(f.split('🔨️modules/')[-1],l,c,m[:170])
