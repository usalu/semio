from pathlib import Path
import difflib
p=Path(__file__).parent
source=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🦀️.rs")
before=source.read_text()
module=(p/"hub-draw-root-visit.rs").read_text().replace("//! 🗺️ Visit compact raster roots borrowed from one typed Draw snapshot.\n","").replace("use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot,raster_blob::{BlobReference,RasterError}};","use crate::raster_blob::{BlobReference,RasterError};")
after=before+"\n"+module
(p/"hub-draw-snapshot-root-visitor.DRAFT.patch").write_text("".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(source),tofile="b/"+str(source))))
