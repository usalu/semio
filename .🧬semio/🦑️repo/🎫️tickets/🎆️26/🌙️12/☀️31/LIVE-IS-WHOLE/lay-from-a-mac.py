"""📥️ Lays new files of one Mac as a stage, byte for byte, refusing any path live has. Writes the list with sums and times beside it. Lands nothing. Usage, from the checkout root: python3 -I lay-from-a-mac.py <name of the stage> <g1-mXX> <title> <path…>"""
import glob,hashlib,json,os,shutil,subprocess,sys,tempfile,time
n,m,title,P=sys.argv[1],sys.argv[2],sys.argv[3],sys.argv[4:];D=os.path.dirname(os.path.abspath(__file__));T=os.path.expanduser("~/.local/share/semio/")+n+"/";shutil.rmtree(T,ignore_errors=True);rows=[]
for p in P:
    if os.path.lexists(p):sys.exit("live has it: "+p)
    o=tempfile.mkdtemp();subprocess.run([sys.executable,"-I",D+"/on-the-machine.py",m,o,p],capture_output=True);f=glob.glob(o+"/*")
    if len(f)!=1:sys.exit("not read: "+p)
    os.makedirs(os.path.dirname(T+"tree/"+p),exist_ok=True);shutil.copyfile(f[0],T+"tree/"+p);shutil.rmtree(o);rows.append({"path":p,"machine":m,"sha256":hashlib.sha256(open(T+"tree/"+p,"rb").read()).hexdigest()})
json.dump({"version":1,"id":n.removesuffix("-stage"),"lane":"agent","title":title,"after":[],"deletes":[],"bases":{p:None for p in P}},open(T+"stage.json","w"),ensure_ascii=False);print(time.strftime("%T"),*(r["sha256"][:8]+" "+r["path"][-60:] for r in rows),sep="\n  ")
