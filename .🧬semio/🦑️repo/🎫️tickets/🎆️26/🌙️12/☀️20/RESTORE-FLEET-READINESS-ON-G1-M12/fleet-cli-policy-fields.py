"""🔬 Compare embedded reader policy fields against one captured authored cut."""
from collections import Counter
from pathlib import Path
import hashlib,json,mmap,os,runpy,stat
T=Path(__file__).parent; scan=runpy.run_path(str(T/'fleet-cli-embedded-readiness.py')); policies=scan['PAIR']['POLICIES']; keys=sorted(scan['READY_KEYS']); marker=object()
def ident(s):return (s.st_dev,s.st_ino,s.st_size,s.st_mtime_ns,s.st_ctime_ns)
def capture(p):
 before=p.stat();fd=os.open(p,os.O_RDONLY|os.O_NOFOLLOW)
 try:
  if ident(os.fstat(fd))!=ident(before) or not stat.S_ISREG(before.st_mode) or before.st_size>192*1024:raise ValueError('authored source identity')
  with os.fdopen(fd,'rb',closefd=False) as f:raw=f.read(192*1024+1)
  if len(raw)!=before.st_size or ident(os.fstat(fd))!=ident(before) or ident(p.stat())!=ident(before):raise ValueError('authored source changed')
  return raw,before
 finally:os.close(fd)
raws={};facts={}
for name,p in policies.items():raws[name],facts[name]=capture(p)
authored={n:json.loads(b) for n,b in raws.items()}
def limits(name,obj):
 return obj.get('policy',{}).get('roster',{}) if name=='roster' else obj.get('definitions',{}).get('WorkerReadPolicy',{}).get('const',{})
def differences(a,b,path=()):
 if isinstance(a,dict) and isinstance(b,dict):
  for key in sorted(set(a)|set(b)):
   if key not in a or key not in b:yield path+(key,), 'missing-member';continue
   yield from differences(a[key],b[key],path+(key,))
 elif isinstance(a,list) and isinstance(b,list):
  if len(a)!=len(b):yield path, 'array-length'
  for i,(x,y) in enumerate(zip(a,b)):yield from differences(x,y,path+(str(i),))
 elif type(a)!=type(b) or a!=b:yield path,'value'
def line(name,doc,sha,offset):
 want=limits(name,authored[name]);got=limits(name,doc);use=['deadlineMilliseconds'] if name=='roster' else keys
 fields={k:{'authored':want.get(k),'embedded':got.get(k),'present':k in got,'validPositiveInteger':type(got.get(k)) is int and got[k]>0,'same':k in got and type(got[k]) is type(want.get(k)) and got[k]==want.get(k)} for k in use}
 diffs=list(differences(authored[name],doc));cat=Counter();examples=[]
 for path,reason in diffs:
  s='/'.join(path);kind='policy-field' if (name=='roster' and path[:2]==('policy','roster')) or (name=='workerRead' and path[:3]==('definitions','WorkerReadPolicy','const')) else ('text-or-description' if any(k in path for k in ('title','description','$comment','messages','Texts')) else 'other-schema')
  cat[kind]+=1
  if len(examples)<16:examples.append({'path':s,'kind':kind,'difference':reason})
 return {'offset':offset,'embeddedJsonSha256':sha,'fields':fields,'differenceKinds':dict(cat),'differenceExamples':examples,'semanticEquals':not diffs}
records=[('installed',Path.home()/'.local/share/semio/repo/g/aecb80d797ec04c1a12b6fe30a1f6a39ba5ee54fc820090d7bc3dd3caa009a7b/repo','1a3ad2ef30effd5d4d728a0f5fd1a7a09bb99c0cad89cc725ff04c8a1cae60b6'),('promoted',Path('/Volumes/semio-store/v1/native/darwin-aarch64/001797831175781-fb1d489bee6b1ff4/repo'),'fb1d489bee6b1ff43b9af8d6533f8103549c396a83b92c89f23950efc9ef9ce7')];result={}
for label,path,expected in records:
 fd=os.open(path,os.O_RDONLY|os.O_NOFOLLOW)
 try:
  before=os.fstat(fd)
  if not stat.S_ISREG(before.st_mode) or not 4096<=before.st_size<=384*1024**2:raise ValueError('binary bounds')
  with mmap.mmap(fd,0,access=mmap.ACCESS_READ) as data:
   digest=hashlib.sha256(data).hexdigest()
   if digest!=expected:raise ValueError('binary digest changed')
   docs={name:[line(name,doc,sha,offset) for offset,doc,sha in scan['documents'](data,raw)] for name,raw in raws.items()}
  if ident(os.fstat(fd))!=ident(before) or ident(path.stat())!=ident(before):raise ValueError('binary changed')
  result[label]={'binarySha256':digest,'documents':docs}
 finally:os.close(fd)
for name,p in policies.items():
 if ident(p.stat())!=ident(facts[name]):raise ValueError('authored source changed during scan')
print(json.dumps({'authoredSha256':{k:hashlib.sha256(v).hexdigest() for k,v in raws.items()},'results':result},ensure_ascii=False))
