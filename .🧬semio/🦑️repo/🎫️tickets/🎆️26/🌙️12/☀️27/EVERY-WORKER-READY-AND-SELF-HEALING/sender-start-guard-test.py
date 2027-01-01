"""🧪️ Tries sender-start-guard.py on a made-up store and a stand-in mesh: unsealed is switched off, sealed with three old files too, sealed with new work, repeats of the base and two old files stays on, no new start does nothing. Usage: sender-start-guard-test.py"""
import json,os,subprocess,sys,tempfile,time
H=os.path.dirname(os.path.abspath(__file__));M=["g1-m01","g1-m07","g1-m10","g1-m14","g1-m15"];now=lambda:int(time.time()*1000)
with tempfile.TemporaryDirectory() as d:
    def put(m,f,x):open(f"{d}/{m}/{f}.new","w").write(json.dumps(x));os.replace(f"{d}/{m}/{f}.new",f"{d}/{m}/{f}")
    for m in M:os.makedirs(f"{d}/{m}/segments");put(m,"activity.json",{"startedMs":now()-9e8,"stage":"follow"});put(m,"attest.json",{"wallMs":now(),"publishGround":"ok"});open(f"{d}/{m}/segments/000001.jsonl","w").write('{"path":"before","hlc":"1000000000000-0","operation":"put"}\n')
    open(d+"/mesh","w").write(f"#!{sys.executable}\nimport json,sys,time\nm,v=sys.argv[2:4]\nif v=='sync-off':open({d!r}+'/off','a').write(m+chr(10));print(json.dumps({{'ok':True}}))\nelse:\n i=json.load(sys.stdin);n=time.time()*1000;print(json.dumps({{'ok':True,'result':{{'rows':[{{'dir':x,'entries':[['o%d'%k,'f',1,n-9e7] for k in range(9)]+[['n%d'%k,'f',1,n-1000] for k in range(9)]}} for x in i['dirs']]}}}}))\n");os.chmod(d+"/mesh",0o755)
    p=subprocess.Popen([sys.executable,"-u",H+"/sender-start-guard.py","0.006","--machines",",".join(M),"--store",d,"--mesh",d+"/mesh","--wait","3","--follow","12","--every","0.3"],stdout=subprocess.PIPE,text=True);time.sleep(2);s=now()
    for m,g in zip(M[:4],("unsealed","ok","ok","ok")):put(m,"activity.json",{"startedMs":s,"stage":"follow"})
    time.sleep(2)
    for m,g in zip(M[:4],("unsealed","ok","ok","ok")):put(m,"attest.json",{"wallMs":now(),"publishGround":g})
    time.sleep(1);e=lambda p,**k:json.dumps({"hlc":f"{now()}-0","operation":"put","path":p,"sha256":"a","base":"b",**k})+"\n"
    open(f"{d}/g1-m07/segments/000001.jsonl","a").write(e("x/o1")+e("x/o2")+e("x/o3")+e("x/n1"));open(f"{d}/g1-m10/segments/000001.jsonl","a").write("".join(e(f"x/n{i}") for i in range(9))+e("x/o1")+e("x/o2")+"".join(e(f"x/o{i}",base="a") for i in range(3,9)));open(f"{d}/g1-m14/segments/000001.jsonl","a").write("".join(json.dumps({"hlc":f"{s-60000}-0","operation":"put","path":f"x/o{i}","sha256":"a","base":"b"})+"\n" for i in range(5)))
    out=p.communicate(timeout=120)[0];off=sorted(open(d+"/off").read().split());assert off==["g1-m01","g1-m07"],(off,out);assert "g1-m10 ten minutes over, left on" in out and "2 old" in out and "g1-m14 ten minutes over" in out and "RING g1-m15" not in out,out;print("green: switched off",off)
