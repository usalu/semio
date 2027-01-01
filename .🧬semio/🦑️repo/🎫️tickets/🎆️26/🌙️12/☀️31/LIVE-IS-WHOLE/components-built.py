"""🧩️ Which of the packages a big check was asked for were really built, by Cargo's own list in its log. Reads only. Usage: python3 -I components-built.py <output folder,…> <id in the pool,…>"""
import json,os,sys
S=os.path.expanduser("~/.local/share/semio/");A=set()
for o in sys.argv[1].split(","):
    for l in open(S+o+"/cargo.log",encoding="utf8",errors="replace"):
        if l.startswith('{"reason":"compiler-artifact"'):A.add(json.loads(l)["target"]["name"].replace("-","_"))
W=[p for l in open(S+"rce-logs/20261231/pool.jsonl",encoding="utf8") if l.strip() for q in [json.loads(l)] if q["id"] in sys.argv[2].split(",") for p in q["packages"].split(",")]
yes=[w for w in W if w.replace("-","_") in A];no=[w for w in W if w not in yes];short=lambda x:x.replace("semio-hub-","").replace("-component","") or x
print(len(W),"asked;",len(yes),"built:",", ".join(map(short,yes)));print(len(no),"not built:",", ".join(map(short,no)))
