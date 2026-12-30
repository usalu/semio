"""📋 Ensure the form oracle rejects changed widget identity, flags and values."""
import subprocess,sys,tempfile
from pathlib import Path
from pypdf import PdfWriter
from pypdf.generic import NameObject,NumberObject,TextStringObject
root=Path(__file__).parent;script=root/'inherited-form-journey-oracle.py'
with tempfile.TemporaryDirectory(dir=root/'🗑️generated',prefix='inherited-form-test-') as tmp:
 source=Path(tmp)/'input.pdf'
 def run(*args):return subprocess.run([sys.executable,str(script),*map(str,args)],capture_output=True,text=True)
 result=run('create',source);assert result.returncode==0,result.stderr
 assert run('check',source).returncode==0
 for kind in ('locked-flag','editable-flag','value','slot'):
  w=PdfWriter(clone_from=source);a=w.pages[0]['/Annots']
  if kind=='locked-flag':a[0].get_object()[NameObject('/Ff')]=NumberObject(0)
  elif kind=='editable-flag':a[1].get_object().pop('/Ff')
  elif kind=='value':a[1].get_object()[NameObject('/V')]=TextStringObject('Other')
  else:a.reverse()
  out=Path(tmp)/(kind+'.pdf')
  with out.open('wb') as f:w.write(f)
  assert run('check',out).returncode!=0,kind
 print('inherited form fixture and four negative controls passed')
