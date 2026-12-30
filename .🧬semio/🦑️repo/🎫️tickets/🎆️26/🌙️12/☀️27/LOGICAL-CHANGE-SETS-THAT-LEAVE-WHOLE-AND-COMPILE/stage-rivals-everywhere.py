"""👥️ Does another machine hold its own version of a new file of a stage? Asks every reachable machine for the stage's paths by checksum. Usage: python3 -I stage-rivals-everywhere.py <stage>"""
import concurrent.futures,hashlib,json,os,sys
L=os.path.expanduser("~/.local/share/semio/");S=L+sys.argv[1]+"/";P=list(json.load(open(S+"stage.json"))["bases"]);W={p:hashlib.sha256(open(S+"tree/"+p,"rb").read()).hexdigest() for p in P};ns={};exec(open(L+"mesh_ask.py").read(),ns);M=["m%02d"%i for i in(1,2,3,6,7,8,10,11,14,15,16,17,18,20,21,22)]
def one(m):
    rows,left=ns["ask"](m,"read",P,seconds=110,partly=True);return m,rows,left
same={};rival=[];quiet=[]
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    for m,rows,left in pool.map(one,M):
        if left:quiet.append((m,len(left)))
        for r in rows:
            if r.get("sha256"):
                if r["sha256"]==W[r["path"]]:same[m]=same.get(m,0)+1
                else:rival.append((m,r["sha256"][:8],r["path"]))
print("same bytes",same,"| not compared",quiet,"| other bytes",len(rival));[print("  ",*x) for x in rival]
