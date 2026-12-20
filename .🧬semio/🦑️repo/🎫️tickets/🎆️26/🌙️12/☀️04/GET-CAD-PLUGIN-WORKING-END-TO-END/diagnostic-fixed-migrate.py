import re, subprocess
from pathlib import Path
paths=subprocess.check_output(['rg','-l',r'RetainedDiagnosticSpec\s*\{','--glob','*.rs'],text=True).splitlines()
for path in paths:
 if '⚠️diagnostic' in path: continue
 p=Path(path); source=p.read_text(); edits=[]
 for m in re.finditer(r'\bRetainedDiagnosticSpec\s*\{',source):
  start=m.end(); stack=['}']; quote=None; escape=False; fields=[]; last=start
  for i in range(start,len(source)):
   c=source[i]
   if quote:
    if escape: escape=False
    elif c=='\\': escape=True
    elif c==quote: quote=None
    continue
   if c=='"': quote=c; continue
   if c in '([{': stack.append({'(':')','[':']','{':'}'}[c]);continue
   if c in ')]}':
    if not stack or c!=stack[-1]: break
    stack.pop()
    if not stack: fields.append(source[last:i].strip()); end=i+1;break
   elif c==',' and len(stack)==1: fields.append(source[last:i].strip());last=i+1
  else: continue
  fields=[x for x in fields if x]; values={}; valid=True
  for field in fields:
   match=re.fullmatch(r'(level|code|message)(?:\s*:\s*(.+))?',field,re.S)
   if not match or match[1] in values: valid=False;break
   values[match[1]]=match[2] or match[1]
  if valid and set(values)=={'level','code','message'}:
   replacement='RetainedDiagnosticSpec::fixed('+', '.join(values[x] for x in ('level','code','message'))+')'
   edits.append((m.start(),end,replacement))
 if edits:
  for start,end,replacement in reversed(edits): source=source[:start]+replacement+source[end:]
  p.write_text(source); print(f'{len(edits)} {path}')
