"""🔎️ The last look before new files of a Mac land: for each file of the stage says whether live has the path, whether the author's Mac still has exactly the stage's bytes, and what the other running Macs have there. Ends with 0 only when live has none, the author's is equal, and every other Mac has nothing or the same size. Reads only. Usage, from the checkout root: python3 -I new-files-last-look.py <stage> <author's Mac, g1-m15>"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import glob,hashlib,json,os,shutil,subprocess,sys,tempfile,time
S=os.path.expanduser("~/.local/share/semio/")+sys.argv[1];a=sys.argv[2];D=os.path.dirname(os.path.abspath(__file__));P=list(json.load(open(S+"/stage.json"))["bases"]);h=lambda f:hashlib.sha256(open(f,"rb").read()).hexdigest();bad=0
for p in P:
    o=tempfile.mkdtemp();subprocess.run([sys.executable,"-I",D+"/on-the-machine.py",a,o,p],capture_output=True);f=glob.glob(o+"/*");live=os.path.lexists(p);same=len(f)==1 and h(f[0])==h(S+"/tree/"+p);shutil.rmtree(o);bad+=live or not same;print("live HAS IT" if live else "not on live","| "+a,"the same bytes" if same else "DIFFERS OR NO ANSWER",h(S+"/tree/"+p)[:8],p[-80:])
dirs=sorted({os.path.dirname(p) for p in P})
for m in("m01","m07","m10","m14","m15","m16","m18","m21"):
    try:rows=json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs},ensure_ascii=False)],capture_output=True,text=True,timeout=40).stdout)["result"]["rows"]
    except Exception:bad+=1;print(m,"NO ANSWER");continue
    got={w["dir"]+"/"+e[0]:e[2] for w in rows for e in w.get("entries",[])};x=[p for p in P if p in got];d=[p[-60:] for p in x if got[p]!=os.path.getsize(S+"/tree/"+p)];bad+=len(d);print(m,len(x),"of",len(P),"there","| OTHER SIZE: "+str(d) if d else "")
print(time.strftime("%T"),"ALL HOLDS" if not bad else "NOT YET");sys.exit(bool(bad))
