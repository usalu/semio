"""🔴️ Lists the crates that did not compile in the logs of carried checks, each with its number of errors, its first error and how many packages of a lock file hang on it, directly or through others, most first; `at most` is the lock file's own count, which holds test and optional ones too. Dependencies that only tests need and optional ones are left out (so a crate that only a feature brings in may hang on too), read from the manifests, whose folders the third kind of file names (`name<tab>folder` a line, below the source). Reads only files. Usage: python3 -I red-list.py <lock file> <source folder> <crates file> <log…>"""
import collections,re,sys
back=collections.defaultdict(set);most=collections.defaultdict(set);local={}
for x in open(sys.argv[1],encoding="utf8").read().split("[[package]]")[1:]:
    m=re.search(r"^dependencies = \[(.*?)^\]",x,re.S|re.M)
    for q in re.findall(r'"(.+?)"',m[1] if m else ""):most[q.split()[0]].add(re.search(r'^name = "(.+)"',x,re.M)[1])
known={re.search(r'^name = "(.+)"',x,re.M)[1] for x in open(sys.argv[1],encoding="utf8").read().split("[[package]]")[1:] if "\nsource = " not in x}
for l in open(sys.argv[3],encoding="utf8"):
    n,d=l.rstrip("\n").split("\t")[:2]
    if n in known:local[n]=d
for n,d in local.items():
    try:t=open(f"{sys.argv[2]}/{d}/Cargo.toml",encoding="utf8").read()
    except OSError:continue
    for h,body in re.findall(r"^\[([^\[\]]+(?:\[[^\]]*\][^\]]*)?)\]\n(.*?)(?=^\[|\Z)",t,re.S|re.M):
        if "dev-dependencies" in h or "dependencies" not in h:continue
        one=re.search(r"dependencies\.([\w-]+|\"[^\"]+\")$",h)
        for k,v in ([(one[1].strip('"'),body)] if one else re.findall(r"^\"?([\w-]+)\"?\s*[.=](.*)$",body,re.M)):
            if re.search(r"optional\s*=\s*true",v):continue
            r=re.search(r'package\s*=\s*"([^"]+)"',v);back[r[1] if r else k].add(n)
def above(n,back=back):
    seen=set();q=[n]
    while q:
        for p in back[q.pop()]:
            if p not in seen:seen.add(p);q.append(p)
    return seen
red={}
for f in sys.argv[4:]:
    t=re.sub(r"\x1b\[[0-9;]*m","",open(f,errors="replace").read());last=[]
    for m in re.finditer(r"^(error(?:\[E\d+\])?: .*)\n(?:\s*--> (.*))?",t,re.M):
        c=re.search(r"could not compile `([^`]+)`.*?due to (?:(\d+) )?previous errors?",m[1]) or re.search(r"could not compile `([^`]+)`",m[1])
        if c:
            n=int(c[2]) if c.lastindex and c.lastindex>1 and c[2] else 1
            if c[1] not in red:
                mine=last[-n:] or [("",None)];red[c[1]]=(n,mine[0][0][:200],(mine[0][1] or "")[-150:])
            last=[]
        else:last.append((m[1],m[2]))
rows=sorted(((len(above(n)),len([a for a in above(n,most) if a in known]),sum(a.endswith("-component") for a in above(n)),n,*v) for n,v in red.items()),reverse=True)
print(len(rows),"red crates; of",len(local),"local packages,",len(set().union(*[above(r[3])|{r[3]} for r in rows]) if rows else set()),"are red or hang on a red one")
for r in rows:print(f"at least {r[0]}, at most {r[1]} packages, {r[2]} components | {r[3]} | {r[4]} errors | {r[5]} | {r[6]}")
