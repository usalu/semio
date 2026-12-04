"""🧪 Join preview cancellation to staged paged tree removal."""
from pathlib import Path
p=Path(__file__).resolve().parent
s=(p/'audit-xlsx-overlap-preview-record.py').read_text()
anchor="read=Path.read_text"
assert s.count(anchor)==1
extra="""
s=s.replace('let b=[1,129,1,129];for _ in 0..100_000 {if sweep.record_job.as_ref().and_then(|j|j.insertion.as_ref()).is_some_and(|c|c.depth>=2){break;}let(_,status)=sweep.record_step(b,1);if let OverlapRecordStatus::NeedStorage(d)=status{sweep.reserve(d).unwrap();}}', 'for _ in 0..100_000 {if sweep.tree_remove.as_ref().is_some_and(|c|c.depth>=2){break;}let(_,status)=sweep.advance(1);assert_ne!(status,OverlapStatus::Clear);}')
s=s.replace('sweep.record_job.as_ref().unwrap().insertion.as_ref().expect("record path").depth','sweep.tree_remove.as_ref().expect("removal path").depth')
s=s.replace('preview.vacancy.sweep.record_job.as_mut().unwrap().insertion.as_mut().unwrap().path.list','preview.vacancy.sweep.tree_remove.as_mut().unwrap().path.list')
s=s.replace('OverlapInlineOwner::Record','OverlapInlineOwner::Removal')
s=s.replace('joined preview/record path:', 'joined preview/removal path:')
"""
s=s.replace(anchor,extra+'\n'+anchor,1)
anchor=' return data'
assert s.count(anchor)==1
patch = """
staged=once(staged,'    parents: [usize; AVL_DEPTH],\\n    right: [bool; AVL_DEPTH],','    path: PathOwner,')
staged=once(staged,'parents: [0; AVL_DEPTH], right: [false; AVL_DEPTH],','path: PathOwner::new(),')
staged=once(staged,'                                cursor.parents[cursor.depth] = current;\\n                                cursor.right[cursor.depth] = right;', '                                cursor.path.push(PathEntry { node: current, right });')
staged=once(staged,'                            cursor.parents[cursor.depth] = current;\\n                            cursor.right[cursor.depth] = false;', '                            cursor.path.push(PathEntry { node: current, right: false });')
staged=once(staged,'                        let parent = cursor.parents[cursor.depth];\\n                        self.nodes[parent].left = cursor.subtree;', '                        let PathEntry { node: parent, .. } = cursor.path.pop();\\n                        self.nodes[parent].left = cursor.subtree;')
staged=once(staged,'                        let parent = cursor.parents[cursor.depth];\\n                        if cursor.right[cursor.depth] {', '                        let PathEntry { node: parent, right } = cursor.path.pop();\\n                        if right {')
"""
marker="source=Path('🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs').read_text()"
addon="  marker="+repr(marker)+"\n  patch="+repr(patch)+"\n  assert data.count(marker)==1\n  data=data.replace(marker,patch+marker,1)\n"
s=s.replace(anchor,addon+'\n'+anchor,1)
exec(compile(s,str(p/'audit-xlsx-overlap-preview-remove.py'),'exec'),{'__file__':str(p/'audit-xlsx-overlap-preview-remove.py'),'__name__':'__main__'})
