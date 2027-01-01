"""🧪️ Tries kept-apart.py with a stand-in board: one entry per Mac, none a second time, a new one when the list changes, a wrong sum is named and not used, an empty list gives none, a refusing board is tried again."""
import hashlib,json,os,subprocess,sys,tempfile
H=os.path.dirname(os.path.abspath(__file__))
with tempfile.TemporaryDirectory() as d:
    open(d+"/board.py","w").write(f"import sys,os\nn=os.path.getsize({d!r}+'/n') if os.path.exists({d!r}+'/n') else 0\nopen({d!r}+'/n','a').write('x')\nopen({d!r}+'/last','w').write(' '.join(sys.argv[1:]))\nif n==0:sys.exit('down')\nprint('reported blocker x-%d'%n)\n")
    def put(m,rows,bad=False):
        os.makedirs(d+"/o/"+m,exist_ok=True);b=json.dumps({"atMs":2,"bornMs":1,"fresh":False,"rows":rows,"takes":1},ensure_ascii=False);json.dump({"version":1,"sha256":"0"*64 if bad else hashlib.sha256(b.encode()).hexdigest(),"body":b},open(d+"/o/"+m+"/first-start.json","w"))
    run=lambda:[l.split(" ",2)[2] for l in subprocess.run([sys.executable,H+"/kept-apart.py","1",d+"/log","--origins="+d+"/o","--state="+d+"/s","--board="+sys.executable+" "+d+"/board.py","--once"],capture_output=True,text=True,check=True).stdout.splitlines()]
    R=[["✏️s/🔌️plugins/a/b/x%d.rs"%i,"a"*64,3,1797000000000,1] for i in range(2067)];put("g1-m22",R);put("g1-m14",[]);put("g1-m02",R[:3],True)
    a=run();assert len(a)==3 and a[0].startswith("NOT USED") and a[2].startswith("BOARD DID NOT TAKE g1-m22"),a
    a=run();assert len(a)==1 and a[0].startswith("ENTRY g1-m22 2067 files"),a;t=open(d+"/last").read();assert "2067 own files" in t and "2067 eigene Dateien" in t and "✏️s/🔌️plugins/a (2067)" in t,t
    assert run()==[];put("g1-m22",R[:5]);a=run();assert len(a)==1 and "5 files" in a[0],a;print("green,",os.path.getsize(d+"/n"),"calls of the board")
