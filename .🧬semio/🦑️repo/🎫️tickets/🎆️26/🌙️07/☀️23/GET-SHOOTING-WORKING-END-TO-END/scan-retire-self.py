from pathlib import Path
import re,sys
roots=[Path(value) for value in sys.argv[1:]] or [Path("✏️s/🔌️plugins/🗄️stdio"),Path("✏️s/🔌️plugins/🎥️shooting")]
lex=re.compile(r'//[^\n]*|/\*[\s\S]*?\*/|r\#*"[\s\S]*?"\#*|"(?:\\.|[^"\\])*"',re.M)
derive=re.compile(r'#\s*\[\s*derive\s*\(([^\]]*?)\)\s*\]',re.S)
decl=re.compile(r'\b(struct|enum|union|impl|fn)\s+([A-Za-z_][A-Za-z_0-9]*)')
files=owners=0;bad=[]
for root in roots:
 for path in root.rglob('*.rs'):
  if any(part in ('target','node_modules') for part in path.parts):continue
  files+=1
  text=path.read_text(encoding="utf-8")
  masked=lex.sub(lambda m: re.sub(r'[^\n]',' ',m.group()),text)
  for m in derive.finditer(masked):
   if not re.search(r'\bRetireOwned\b',m.group(1)):continue
   n=decl.search(masked,m.end())
   if not n or n.group(1) not in ('struct','enum','union'):continue
   start=n.end(); delimiters=[(masked.find(ch,start),ch) for ch in '{(;'];delimiters=[(i,ch) for i,ch in delimiters if i>=0]
   if not delimiters:continue
   pos,ch=min(delimiters); owners+=1
   if ch==';': continue
   close={"{":"}","(":")"}[ch];depth=1;end=pos+1
   while end<len(masked) and depth:
    if masked[end]==ch:depth+=1
    elif masked[end]==close:depth-=1
    end+=1
   if depth: print("UNPARSED",path, n.group(2));continue
   body=masked[pos:end]
   for token in re.finditer(r'\bSelf\b',body):
    line=masked.count("\n",0,pos+token.start())+1
    bad.append((str(path),line,n.group(2),text.splitlines()[line-1].strip()))
print(f"roots {len(roots)} Rust files {files} derived declarations {owners} Self matches {len(bad)}")
for row in bad:print(*row,sep=":")
