"""🧪 Split vector step's large phase-transition moves into separately entered frames."""
from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent
source=p/'🗑️generated/draw-scene-phase-coordinator-dec12.rs'
s=source.read_text()
assert hashlib.sha256(source.read_bytes()).hexdigest()=='2680d505daad7a24c348f662bcdcecf498a04d9b5158248f52430a56130653c7'
start=s.index(' fn step(&mut self,document:&impl DrawingSceneSource,work:&mut RetainedWorkLedger',s.index('pub struct DocumentVectorJob'))
match=s.index('  match self.progress.phase{',start)
prefix=s[start:match]
lines=prefix.splitlines()
assert len(lines)==4 and all(lines[i].startswith('  if self.') for i in range(1,4))
helpers=[]
for name,line in zip(('archive_child','archive_plan','begin_phase'),lines[1:]):
 condition,body=line.strip().split('{',1)
 assert body.endswith('}')
 body=body[:-1].replace('return Ok(());','return Ok(());')
 helpers.append(f"  #[inline(never)]\n  fn {name}(&mut self,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<(),DocumentSceneError>{{{body}Ok(())}}\n")
step=lines[0]+'\n'+''.join(f'   {lines[i].strip().split("{",1)[0]}{{return self.{name}(work,effect);}}\n' for i,name in enumerate(('archive_child','archive_plan','begin_phase'),1))
s=s[:start]+''.join(helpers)+step+s[match:]
for phase in ('preparation','trace','text','boolean'):
 marker=f' fn advance_{phase}('
 start=s.index(marker,s.index('pub struct DocumentVectorJob'))
 line_start=s.index('  if ',start)
 line_end=s.index('}let child=',line_start)+1
 block=s[line_start:line_end]
 condition,body=block.strip().split('{',1)
 assert body.endswith('}')
 body=body[:-1]
 extra='document:&impl DrawingSceneSource,' if phase=='preparation' else ''
 call='document,' if phase=='preparation' else ''
 helper=f" #[inline(never)]\n fn finish_{phase}(&mut self,{extra}work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<(),DocumentSceneError>{{{body}Ok(())}}\n"
 s=s[:line_start]+'  '+condition+'{return self.finish_'+phase+'('+call+'work,effect);}'+s[line_end:]
 s=s[:start]+helper+s[start:]
old='let(close,plan)=self.texts.take().ok_or_else(DocumentSceneError::held)?.into_retirement();'
new='let Some(text)=self.texts.take() else{return Err(DocumentSceneError::held())};let(close,plan)=text.into_retirement();'
assert s.count(old)==1;s=s.replace(old,new)
out=p/'🗑️generated/draw-scene-phase-safe-stack-dec12.rs';out.write_text(s)
print('candidate',hashlib.sha256(out.read_bytes()).hexdigest())
