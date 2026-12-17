from pathlib import Path
import difflib
p=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🦀️.rs")
before=base.read_text();anchor="use store::PackError;\n";assert before.count(anchor)==1
after=before.replace(anchor,anchor+"\n#[path = \"🗺️root-visit.rs\"]\npub mod root_visit;\n",1)
mod=(p/"hub-draw-token-roots.rs").read_text().replace("semio_framework_pack_record_retained::{","store::pack_rt::{").replace("semio_s_artifact_draw_drawing_model::raster_blob::","crate::raster_blob::")
out="".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(base),tofile="b/"+str(base)))
new=base.parent/"🗺️root-visit.rs";out+="".join(difflib.unified_diff([],mod.splitlines(keepends=True),fromfile="/dev/null",tofile="b/"+str(new)))
(p/"hub-draw-pack-projection.DRAFT.patch").write_text(out)
