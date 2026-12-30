"""✂️ Splits an unlanded stage of new ticket files into portions of at most 100, files of shared tickets first and apart (land-rule.py); the old stage goes to <folder>. Usage: python3 -I split-held.py <m22-held-3-stage> <folder>"""
import glob,json,os,re,shutil,sys
C=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/.local/share/semio/");R={};exec(open(C+"/land-rule.py",encoding="utf8").read().split('\nif "--test"')[0],R);n=sys.argv[1];m=n[:3];assert not glob.glob(L+n+"-rollback-*");j=json.load(open(L+n+"/stage.json"));assert all(v is None for v in j["bases"].values());both=R["shared"]();P=sorted(j["bases"]);k=max(int(x) for x in re.findall(rf"^{m}-held-(\d+)-","\n".join(os.listdir(L)),re.M))
for part in [s[i:i+100] for s in([p for p in P if R["ticket"](p) in both],[p for p in P if R["ticket"](p) not in both]) for i in range(0,len(s),100)]:
    k+=1;D=f"{L}{m}-held-{k}-stage/"
    for p in part:os.makedirs(os.path.dirname(D+"tree/"+p),exist_ok=True);shutil.copy2(L+n+"/tree/"+p,D+"tree/"+p)
    json.dump({**j,"id":f"{m}-held-{k}","bases":{p:None for p in part}},open(D+"stage.json","w"),ensure_ascii=False,indent=1);print(f"{m}-held-{k}-stage",len(part),"shared" if R["ticket"](part[0]) in both else "night")
shutil.move(L+n,sys.argv[2])
