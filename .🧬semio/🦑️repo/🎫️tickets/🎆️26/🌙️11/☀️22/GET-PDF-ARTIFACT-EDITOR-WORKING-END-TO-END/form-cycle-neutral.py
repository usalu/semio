"""🔁 Verify a cyclic Form graph and bounded independent rendering."""
import hashlib,json,pathlib,subprocess,sys
from pypdf import PdfReader
from pypdf.generic import ContentStream
import fitz

def stream(data,attrs=b''):
 return b'<< /Length '+str(len(data)).encode()+b' '+attrs+b' >>\nstream\n'+data+b'\nendstream'

def fixture(path):
 page=b'q 1 0 0 1 10 20 cm /A Do Q\nq 1 0 0 1 100 20 cm /A Do Q\n'
 a=b'BT /F1 12 Tf 0 0 Td (A) Tj ET\nq 1 0 0 1 0 15 cm /B Do Q\n'
 b=b'BT /F1 12 Tf 0 0 Td (B) Tj ET\n/A Do\n'
 objs=[b'<< /Type /Catalog /Pages 2 0 R >>',b'<< /Type /Pages /Count 1 /Kids [3 0 R] >>',b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 70] /Resources << /XObject << /A 5 0 R >> >> /Contents 4 0 R >>',stream(page),stream(a,b'/Type /XObject /Subtype /Form /BBox [0 0 50 50] /Resources << /Font << /F1 7 0 R >> /XObject << /B 6 0 R >> >>'),stream(b,b'/Type /XObject /Subtype /Form /BBox [0 0 50 50] /Resources << /Font << /F1 7 0 R >> /XObject << /A 5 0 R >> >>'),b'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>']
 pdf=bytearray(b'%PDF-1.7\n%\xe2\xe3\xcf\xd3\n');offsets=[0]
 for i,obj in enumerate(objs,1):offsets.append(len(pdf));pdf+=str(i).encode()+b' 0 obj\n'+obj+b'\nendobj\n'
 xref=len(pdf);pdf+=b'xref\n0 '+str(len(offsets)).encode()+b'\n0000000000 65535 f \n'+b''.join(f'{o:010d} 00000 n \n'.encode() for o in offsets[1:]);pdf+=b'trailer\n<< /Size '+str(len(offsets)).encode()+b' /Root 1 0 R >>\nstartxref\n'+str(xref).encode()+b'\n%%EOF\n'
 path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(pdf)
 return hashlib.sha256(pdf).hexdigest()

def graph(path):
 r=PdfReader(path,strict=True);assert len(r.pages)==1;p=r.pages[0];page_x=p['/Resources']['/XObject'];a_ref=page_x.raw_get('/A');a=a_ref.get_object();b_ref=a['/Resources']['/XObject'].raw_get('/B');b=b_ref.get_object();back=b['/Resources']['/XObject'].raw_get('/A');assert (a_ref.idnum,a_ref.generation)==(back.idnum,back.generation) and a_ref.idnum!=b_ref.idnum
 def ops(obj):return ContentStream(obj,r).operations
 p_ops=ops(p.get_contents());a_ops=ops(a);b_ops=ops(b)
 def calls(items):return [str(x[0][0]) for x in items if x[1]==b'Do']
 def texts(items):return [str(x[0][0]) for x in items if x[1]==b'Tj']
 assert calls(p_ops)==['/A','/A'] and calls(a_ops)==['/B'] and calls(b_ops)==['/A'] and texts(a_ops)==['A'] and texts(b_ops)==['B']
 return {'page_calls':calls(p_ops),'a':a_ref.idnum,'b':b_ref.idnum,'b_back':back.idnum,'a_text':texts(a_ops),'b_text':texts(b_ops)}

def render(path):
 doc=fitz.open(path);page=doc[0];pix=page.get_pixmap(matrix=fitz.Matrix(2,2),alpha=False);words=page.get_text('words',sort=False);return {'words':[w[4] for w in words], 'bounds':[[round(v,2) for v in w[:4]] for w in words], 'render_size':[pix.width,pix.height], 'nonwhite':sum(1 for i in range(0,len(pix.samples),pix.n) if min(pix.samples[i:i+3])<240)}

if __name__=='__main__':
 if len(sys.argv)==3 and sys.argv[1]=='--render':print(json.dumps(render(pathlib.Path(sys.argv[2]))));raise SystemExit(0)
 if len(sys.argv)!=2:raise SystemExit('usage: form-cycle-neutral.py <output-directory>')
 root=pathlib.Path(sys.argv[1]);path=root/'cyclic-forms.pdf';sha=fixture(path);g=graph(path)
 wrong=root/'wrong-target.pdf';raw=path.read_bytes();needle=b'/A 5 0 R';at=raw.rfind(needle);assert at>=0;wrong.write_bytes(raw[:at]+b'/A 6 0 R'+raw[at+len(needle):]);refused=False
 try:graph(wrong)
 except AssertionError:refused=True
 finally:wrong.unlink()
 assert refused
 try:
  child=subprocess.run([sys.executable,__file__,'--render',str(path)],capture_output=True,text=True,timeout=8)
  if child.returncode==0:
   data=json.loads(child.stdout);observed=data['words'];data.update({'status':'expected' if observed==['A','B','A','B'] and data['render_size']==[400,140] and data['nonwhite']>0 and data['bounds'][0][0]<data['bounds'][2][0] else 'different','exit':0})
  else:data={'status':'refused','exit':child.returncode,'stderr':child.stderr[-800:]}
 except subprocess.TimeoutExpired:data={'status':'timeout','seconds':8}
 result={'sha256':sha,'graph':g,'wrong_target_refused':refused,'expected_branch_local':['A','B','A','B'],'mupdf':data};(root/'cycle-oracle.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result));
