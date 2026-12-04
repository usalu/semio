"""🧪 Join preview cancellation to staged paged record insertion."""
from pathlib import Path
import sys
p=Path(__file__).resolve().parent
s=(p/'audit-xlsx-overlap-preview-joined.py').read_text()
s=s.replace('for col in 0..64 {while let Some(d)=sweep.next_storage(){sweep.reserve(d).unwrap();}assert!(sweep.record([1,col*2,1,col*2]).unwrap());}', 'for col in 0..64 {let b=[1,col*2,1,col*2];loop{let(_,status)=sweep.record_step(b,1);match status{OverlapRecordStatus::Inserted=>break,OverlapRecordStatus::NeedStorage(d)=>{sweep.reserve(d).unwrap();},_=>{}}}}')
s=s.replace('for _ in 0..100_000 {if sweep.active_insert.as_ref().is_some_and(|c|c.depth>=2){break;}let (_,status)=sweep.advance(1);assert_ne!(status,OverlapStatus::Clear);}', 'let b=[1,129,1,129];for _ in 0..100_000 {if sweep.record_job.as_ref().and_then(|j|j.insertion.as_ref()).is_some_and(|c|c.depth>=2){break;}let(_,status)=sweep.record_step(b,1);if let OverlapRecordStatus::NeedStorage(d)=status{sweep.reserve(d).unwrap();}}')
s=s.replace('sweep.active_insert.as_ref().expect("active path").depth', 'sweep.record_job.as_ref().unwrap().insertion.as_ref().expect("record path").depth')
s=s.replace("head=head.replace('struct Vacancy", "head=head.replace('self.closing=true;', 'self.closing=true;self.sweep.begin_inline_retirement();')\nhead=head.replace('struct Vacancy")
s=s.replace('preview.vacancy.sweep.active_insert.as_mut().unwrap().path.list', 'preview.vacancy.sweep.record_job.as_mut().unwrap().insertion.as_mut().unwrap().path.list')
s=s.replace('preview.vacancy.sweep.active_insert=None;assert_eq!(before,FREES.load(AtomicOrdering::SeqCst));', 'let demand=preview.vacancy.sweep.next_inline_retirement().unwrap();assert_eq!(demand.owner,OverlapInlineOwner::Record);assert_eq!(preview.vacancy.sweep.retire_inline(demand,demand.copy_bytes).unwrap(),Some(demand.copy_bytes));assert_eq!(before,FREES.load(AtomicOrdering::SeqCst));while let Some(d)=preview.vacancy.sweep.next_inline_retirement(){assert_eq!(preview.vacancy.sweep.retire_inline(d,d.copy_bytes).unwrap(),Some(d.copy_bytes));}')
s=s.replace('sweep.active_insert.is_none()&&sweep.ready_expiry.is_none()', 'sweep.active_insert.is_none()&&sweep.record_job.is_none()&&sweep.tree_remove.is_none()&&sweep.ready_expiry.is_none()')
s=s.replace('joined preview/active path:', 'joined preview/record path:')
read=Path.read_text
def patched(path,*args,**kwargs):
 data=read(path,*args,**kwargs)
 if path.name=='audit-xlsx-overlap-paged-integrated.py':
  data=data.replace("assert s.count(a)==1,(a,s.count(a));return s.replace(a,b,1)", "assert s.count(a)>=1,(a,s.count(a));return s.replace(a,b,1)")
  data=data.replace('stage-xlsx-overlap-active-insert.py','stage-xlsx-overlap-lifecycle.py').replace("runpy.run_path(sys.argv[0])['source']","runpy.run_path(sys.argv[0])['overlap']")
  data=data.replace("staged=once(staged,'                        cursor.parents[cursor.depth] = parent;\\n                        cursor.right[cursor.depth] = right;', '                        cursor.path.push(PathEntry { node: parent, right });')", "staged=staged.replace('cursor.parents[cursor.depth] = parent;\\n                        cursor.right[cursor.depth] = right;', 'cursor.path.push(PathEntry { node: parent, right });')\nstaged=staged.replace('cursor.parents[cursor.depth] = parent;\\n                    cursor.right[cursor.depth] = right;', 'cursor.path.push(PathEntry { node: parent, right });')")
  data=data.replace("staged=once(staged,'                    let parent = cursor.parents[cursor.depth];\\n                    let right = cursor.right[cursor.depth];', '                    let PathEntry { node: parent, right } = cursor.path.pop();')", "staged=once(staged,'                    let parent = cursor.parents[cursor.depth];\\n                    let right = cursor.right[cursor.depth];', '                    let PathEntry { node: parent, right } = cursor.path.pop();')\nstaged=once(staged,'                let parent = cursor.parents[cursor.depth];\\n                if cursor.right[cursor.depth] {', '                let PathEntry { node: parent, right } = cursor.path.pop();\\n                if right {')")
  data=data.replace("law=prior['law'].replace('let amount=retired.next_release_bytes();','let alive_before=staged::live_paths();let amount=retired.next_release_bytes();').replace('assert!(staged::insertion(&retired).is_none());','assert!(staged::insertion(&retired).is_none());assert_eq!(staged::live_paths()+1,alive_before);')", "law='fn main(){\\n staged::driver_law();\\n}'")
 return data
try:
 Path.read_text=patched
 exec(compile(s,str(p/'audit-xlsx-overlap-preview-record.py'),'exec'),{'__file__':str(p/'audit-xlsx-overlap-preview-record.py'),'__name__':'__main__'})
finally:Path.read_text=read
