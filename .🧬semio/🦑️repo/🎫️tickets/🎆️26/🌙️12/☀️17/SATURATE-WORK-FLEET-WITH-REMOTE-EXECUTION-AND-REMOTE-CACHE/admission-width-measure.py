"""📏️ Runs one test file at a time and records the peak of its whole process tree twice: the physical footprint (`proc_pid_rusage`, the figure `footprint` prints) and the resident size (`ps`); once per run the largest process is read with the `footprint` tool as well."""
import ctypes,json,os,re,subprocess,sys,time
C=ctypes.CDLL(None,use_errno=True);W=os.path.expanduser('~/.local/share/semio/admission-width/')
def foot(pid):
 b=(ctypes.c_uint64*64)()
 return b[9]/2**20 if C.proc_pid_rusage(pid,4,ctypes.byref(b))==0 else None
def tree(root):
 rows=[l.split() for l in subprocess.run(['ps','-Axo','pid=,ppid=,rss='],capture_output=True,text=True).stdout.splitlines()]
 kids={}
 for p,q,r in rows:kids.setdefault(int(q),[]).append((int(p),int(r)/1024))
 out=[];todo=[(root,next((int(r)/1024 for p,q,r in rows if int(p)==root),0))]
 while todo:
  p,r=todo.pop();out.append((p,r));todo+=kids.get(p,[])
 return out
res=[]
for f in sys.argv[1:]:
 t=time.time();pr=subprocess.Popen([W+'t.sh',f],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL);pf=pr_=0;tool=None;own=None
 while pr.poll() is None and time.time()-t<100:
  tr=tree(pr.pid);fs=[(foot(p) or 0,p) for p,_ in tr];s=sum(x for x,_ in fs);pr_=max(pr_,sum(r for _,r in tr))
  if s>pf:
   pf=s
   if tool is None and time.time()-t>1.5:
    big=max(fs);m=re.search(r'Footprint: ([\d.]+) (KB|MB|GB)',subprocess.run(['footprint','-p',str(big[1])],capture_output=True,text=True).stdout)
    if m:tool=float(m[1])*{'KB':1/1024,'MB':1,'GB':1024}[m[2]];own=foot(big[1])
  time.sleep(.15)
 if pr.poll() is None:pr.terminate()
 res.append(dict(file='/'.join(f.split('/')[-3:]),seconds=round(time.time()-t,1),exit=pr.returncode,footprint=round(pf),resident=round(pr_),toolLargest=tool and round(tool),ownLargest=own and round(own)));print(res[-1],flush=True)
json.dump(res,open(W+'evidence/test-peaks.json','a'),ensure_ascii=False,indent=1)
