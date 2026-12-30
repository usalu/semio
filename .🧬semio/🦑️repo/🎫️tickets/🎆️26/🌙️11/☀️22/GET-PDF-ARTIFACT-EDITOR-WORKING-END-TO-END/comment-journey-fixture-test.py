"""💬 Check the fixture oracle rejects missing and altered annotation identities."""
import json,subprocess,sys,tempfile
from pathlib import Path
from pypdf import PdfReader,PdfWriter
from pypdf.generic import NameObject,TextStringObject
root=Path(__file__).parent
script=root/'comment-journey-fixture.py'
with tempfile.TemporaryDirectory(dir=root/'🗑️generated',prefix='comments-fixture-test-') as directory:
 p=Path(directory)/'comments.pdf'
 def check(action,path):return subprocess.run([sys.executable,str(script),action,str(path)],capture_output=True,text=True)
 result=check('create',p)
 assert result.returncode==0,result.stderr
 assert json.loads(result.stdout)['slot83']==167
 assert check('check',p).returncode==0
 for kind in ('missing','changed'):
  writer=PdfWriter(clone_from=p)
  annots=writer.pages[0]['/Annots']
  if kind=='missing':annots.pop()
  else:annots[-1].get_object()[NameObject('/Contents')]=TextStringObject('Different identity')
  q=Path(directory)/(kind+'.pdf')
  with q.open('wb') as out:writer.write(out)
  assert check('check',q).returncode!=0,kind
 print('fixture positive and identity-negative controls passed')
