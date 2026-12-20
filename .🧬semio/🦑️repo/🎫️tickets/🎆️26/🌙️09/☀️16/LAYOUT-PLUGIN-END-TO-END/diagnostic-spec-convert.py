import re, subprocess
from pathlib import Path
paths=subprocess.run(['rg','-l','RetainedDiagnosticSpec\\s*\\{','--hidden','-g','*.rs','-g','!.cache/**','-g','!.🧬semio/**'],text=True,capture_output=True,check=True).stdout.splitlines()

def close(s,i):
 depth=0;quote=False;escape=False
 for j in range(i,len(s)):
  c=s[j]
  if quote:
   if escape:escape=False
   elif c=='\\':escape=True
   elif c=='"':quote=False
  elif c=='"':quote=True
  elif c=='{':depth+=1
  elif c=='}':
   depth-=1
   if depth==0:return j
 raise ValueError('unbalanced')
def fields(body):
 parts=[];start=0;stack=[];quote=False;escape=False
 for i,c in enumerate(body):
  if quote:
   if escape:escape=False
   elif c=='\\':escape=True
   elif c=='"':quote=False
  elif c=='"':quote=True
  elif c in '([{':stack.append(c)
  elif c in ')]}':
   if not stack:return None
   stack.pop()
  elif c==',' and not stack:parts.append(body[start:i].strip());start=i+1
 parts.append(body[start:].strip());values={}
 for part in filter(None,parts):
  m=re.fullmatch(r'(level|code|message)(?::(.*))?',part,re.S)
  if not m or m[1] in values:return None
  values[m[1]]=m[2].strip() if m[2] is not None else m[1]
 return values if set(values)=={'level','code','message'} else None
for name in paths:
 p=Path(name);s=p.read_text();original=s;edits=[]
 for m in re.finditer(r'RetainedDiagnosticSpec\s*\{',s):
  i=s.index('{',m.start());j=close(s,i);v=fields(s[i+1:j]);
  if v:edits.append((i,j,','.join(v[k] for k in ('level','code','message'))))
 if edits:
  for i,j,args in reversed(edits):s=s[:i]+'::fixed('+args+')'+s[j+1:]
  print(name,len(edits))
  if '--write' in __import__('sys').argv:
   assert p.read_text()==original;p.write_text(s)
