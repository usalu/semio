from pathlib import Path
import difflib
p=Path(__file__).parent
f=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/📚️frames/🦀️.rs")
before=f.read_text();assert "pub struct BoundHistoryFrames" not in before
after=before+"\n"+(p/"history-bound-frames.rs").read_text()
r=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🦀️.rs");root=r.read_text();needle="pub use retained_history_source_frames::{RetainedHistorySourceFrames,RetainedHistorySourceFrame,RetainedHistorySourceFramesStep};";assert root.count(needle)==1;changed=root.replace(needle,"pub use retained_history_source_frames::{BoundHistoryFrames,RetainedHistorySourceFrames,RetainedHistorySourceFrame,RetainedHistorySourceFramesStep};",1)
out="".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(f),tofile="b/"+str(f)))
out+="".join(difflib.unified_diff(root.splitlines(keepends=True),changed.splitlines(keepends=True),fromfile="a/"+str(r),tofile="b/"+str(r)))
(p/"history-bound-frames.DRAFT.patch").write_text(out)
