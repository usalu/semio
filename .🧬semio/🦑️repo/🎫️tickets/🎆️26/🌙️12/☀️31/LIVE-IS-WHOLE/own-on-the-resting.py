"""🛌️ Which Macs whose sync is off hold an own text at the paths of the given lists (json rows with path and sha256): size, time and sum of each against what landed. Reads only. Usage, from the checkout root: python3 -I own-on-the-resting.py <json…>"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import glob,hashlib,json,os,shutil,subprocess,sys,tempfile,time
D=os.path.dirname(os.path.abspath(__file__));R={r["path"]:r for f in sys.argv[1:] for r in json.load(open(f,encoding="utf8"))};dirs=sorted({os.path.dirname(p) for p in R})
for m in("m02","m03","m05","m06","m08","m11","m12","m17","m20","m22"):
    got={};bad=0
    for i in range(0,len(dirs),40):
        try:
            for w in json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs[i:i+40]},ensure_ascii=False)],capture_output=True,text=True,timeout=40).stdout)["result"]["rows"]:
                got.update({w["dir"]+"/"+e[0]:e for e in w.get("entries",[])})
        except Exception:bad+=1
    hit=[p for p in R if p in got];print("##",m,len(hit),"NO ANSWER for "+str(bad) if bad else "")
    for p in hit:
        o=tempfile.mkdtemp();s=subprocess.run([sys.executable,"-I",D+"/on-the-machine.py","g1-"+m,o,p],capture_output=True,text=True).stdout;f=glob.glob(o+"/*");h=hashlib.sha256(open(f[0],"rb").read()).hexdigest() if f else hashlib.sha256(open(p,"rb").read()).hexdigest() if " = live " in s and os.path.isfile(p) else "?";shutil.rmtree(o);print("  ","the same" if h==R[p]["sha256"] else "OWN",h[:8],got[p][2],time.strftime("%d %b %H:%M:%S",time.localtime(got[p][3]/1000)),"| landed",R[p]["sha256"][:8],R[p]["machine"],R[p]["written"][5:16],p[-88:])
