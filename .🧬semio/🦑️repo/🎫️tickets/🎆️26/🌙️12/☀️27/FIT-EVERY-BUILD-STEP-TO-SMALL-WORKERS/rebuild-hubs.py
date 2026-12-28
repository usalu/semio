import pickle,re
crates,rev,size,hits=pickle.load(open("g.pkl","rb"))
P={n for n in crates if n.startswith("semio-plugin")}
run=re.compile(r'(editor|viewer|apps?|component|registration|plugin|window|surface|bridge|commands|actions|tests|laws|acceptance|kit)\b')
doc=re.compile(r'-(schema|snapshot|mutations?|mut|model|diff|io|inferences?|rows|family|member|export|write|read|import|entities|styles|tables|document|graphics|base)\b')
isd={n:bool(doc.search(n)) and not run.search(n) and n not in P for n in crates}
idx={n:i for i,n in enumerate(crates)}
def reach(clean):
    # crates reached from the runtime when `clean` crates carry no runtime
    seen={"semio-plugin"}; st=["semio-plugin"]
    while st:
        d=st.pop()
        for r in rev.get(d,()):
            if r not in seen and r not in clean: seen.add(r); st.append(r)
    return seen
clean=set(); base=reach(clean); print("base",len(base))
dc=[n for n in crates if isd[n]]
print("all doc crates clean",len(reach(set(dc))))
cand=sorted([n for n in base if n not in P],key=lambda n:-len(rev.get(n,())))[:60]
print("cands",len(cand))
for step in range(10):
    best=min(cand,key=lambda h:len(reach(clean|{h}))); clean.add(best); cand.remove(best)
    print(step+1,len(reach(clean)),best,"plugin deps:",[d for d in crates[best]["deps"] if d in P][:5],"runtime via:",[d for d in crates[best]["deps"] if d in base][:6])
