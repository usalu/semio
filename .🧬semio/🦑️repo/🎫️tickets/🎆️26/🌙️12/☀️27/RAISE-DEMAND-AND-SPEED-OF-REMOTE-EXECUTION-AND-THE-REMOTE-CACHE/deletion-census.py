#!/usr/bin/env python3
"""🪦️ Counts the deletions a replica daemon still knows, by folder, pattern, origin and day, from its checkpoint `state.ckp`; read-only. Usage: python3 -I deletion-census.py <state.ckp> [out.txt: every deleted path]"""
import collections,re,struct,sys,time
b=open(sys.argv[1],"rb").read();n=int.from_bytes(b[20:24],"little");parts=int.from_bytes(b[28:32],"little");pos=96+parts*32;P={}
for i in range(parts):
    a=96+i*32;ln=int.from_bytes(b[a+24:a+32],"little");P[b[a:a+24].rstrip(b"\0").decode()]=(pos,ln);pos+=ln
part=lambda k:b[P[k][0]:P[k][0]+P[k][1]]
starts=struct.unpack(f"<{n}d",part("book.starts"));lens=struct.unpack(f"<{n}H",part("book.lengths"));pages=part("book.pages");flags=part("files.flags")
ms=struct.unpack(f"<{n}d",part("files.ms"));org=struct.unpack(f"<{n}H",part("files.origin"));origins=part("origins").decode("utf8","replace")
live=set();dead=[]
for i in range(n):
    p=pages[int(starts[i]):int(starts[i])+lens[i]].decode("utf8","replace")
    if flags[i] in(5,7,55,23): dead.append((p,ms[i],org[i]))
    else: live.add(p)
print("live",len(live),"deleted",len(dead));names=[x for x in re.split(r"[\0\n]",origins) if x];print("origins",names[:3],len(names))
bare=lambda p:re.sub("[\u2600-\u27bf\U0001f000-\U0001faff\ufe0f\u200d\U0001f3fb-\U0001f3ff]","",p).lower()
lb=collections.Counter(bare(p) for p in live)
c={k:collections.Counter() for k in("top","two","three","pat","day","org","ext","ren")}
rules=[("🗑️generated","🗑️generated"),("tickets",r"🎫️?tickets/"),("🤖️generated","🤖️generated"),("node_modules","(^|/)node_modules(/|$)"),("dist","(^|/)dist/"),("target","(^|/)target/"),(".cache",r"(^|/)\.cache/"),("⚡️cache","⚡️?cache/"),("tmp file",r"\.tmp$|\.tmp\."),("🏗️build output",r"(^|/)build/"),("hub","🌐️?hub/"),("fixtures","🧫️?fixtures"),("tests","🧪️?tests"),("assets",r"\.(png|jpg|svg|glb|gltf|wasm|pdf|mp4)$")]
for p,t,o in dead:
    s=p.split("/");c["top"][s[0]]+=1;c["two"]["/".join(s[:2])]+=1;c["three"]["/".join(s[:3])]+=1;c["day"][time.strftime("%m-%d",time.localtime(t/1000))]+=1;c["org"][names[o] if o<len(names) else o]+=1;c["ext"][("."+s[-1].rsplit(".",1)[1])[:14] if "." in s[-1] else "-"]+=1
    c["pat"][next((k for k,r in rules if re.search(r,p)),"other")]+=1;c["ren"]["same path without emoji lives" if lb.get(bare(p)) else "gone"]+=1
for k,m in(("top",14),("two",16),("three",26),("pat",20),("ren",4),("day",22),("org",12),("ext",16)):
    print("##",k);[print(f"  {v:8} {100*v/len(dead):5.1f} %  {x}") for x,v in c[k].most_common(m)]
if len(sys.argv)>2: open(sys.argv[2],"w").write("\n".join(f"{int(t)}\t{names[o] if o<len(names) else o}\t{p}" for p,t,o in dead))
