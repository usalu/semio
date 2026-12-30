"""📐 Independently verify target and neighbor text displacement in a PDF."""
import hashlib,json,pathlib,sys
import pymupdf,pypdf
TARGET='TARGETMARK'; NEIGHBOR='NEIGHBORMARK'
def make(path,dx=0,dy=0,neighbor_dx=0):
 d=pymupdf.open(); page=d.new_page(width=400,height=300)
 page.insert_text((60+dx,80+dy),TARGET,fontsize=18);page.insert_text((60+neighbor_dx,150),NEIGHBOR,fontsize=18)
 d.new_page(width=400,height=300).insert_text((60,80),'SECOND PAGE',fontsize=18);d.save(path,deflate=True);d.close()
def measure(path):
 with pymupdf.open(path) as d:
  assert len(d)==2; mu={}
  for word in (TARGET,NEIGHBOR):
   hits=d[0].search_for(word);assert len(hits)==1;mu[word]=[hits[0].x0,hits[0].y0]
  assert 'SECOND PAGE' in d[1].get_text()
 r=pypdf.PdfReader(path,strict=True);assert len(r.pages)==2; py={TARGET:[],NEIGHBOR:[]}
 def visitor(text,cm,tm,font,size):
  for word in py:
   if word in text: py[word].append([tm[4]*cm[0]+tm[5]*cm[2]+cm[4],tm[4]*cm[1]+tm[5]*cm[3]+cm[5]])
 r.pages[0].extract_text(visitor_text=visitor)
 assert all(len(v)==1 for v in py.values()),py
 return {'mupdf':mu,'pypdf':{k:v[0] for k,v in py.items()},'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
def check(source,result,dx,dy):
 a,b=measure(source),measure(result)
 for reader,sy in [('mupdf',1),('pypdf',-1)]:
  for word,expected in [(TARGET,(dx,sy*dy)),(NEIGHBOR,(0,0))]:
   delta=[b[reader][word][i]-a[reader][word][i] for i in range(2)]
   assert all(abs(delta[i]-expected[i])<=1.5 for i in range(2)),(reader,word,delta,expected)
 return {'readers':['pymupdf','pypdf'],'source':a,'saved':b,'targetDelta':[dx,dy],'neighborDelta':[0,0]}
if __name__=='__main__':
 cmd,*args=sys.argv[1:]
 if cmd=='fixture':
  path=pathlib.Path(args[0]);path.parent.mkdir(parents=True,exist_ok=True);make(path);print(json.dumps(measure(path)))
 elif cmd=='check':print(json.dumps(check(pathlib.Path(args[0]),pathlib.Path(args[1]),float(args[2]),float(args[3]))))
 else:raise SystemExit('invalid command')
