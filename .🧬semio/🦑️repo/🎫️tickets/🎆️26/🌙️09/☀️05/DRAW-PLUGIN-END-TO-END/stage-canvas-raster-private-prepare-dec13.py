from pathlib import Path
import difflib
root=Path(__file__).resolve().parents[7]
ticket=Path(__file__).parent
p=root/"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🪣️packet-image-and-blend/🦀️.rs"
s=p.read_text(); marker="pub fn queue_canvas_image_upload_sized("
assert s.count(marker)==1
candidate=s.replace(marker,(ticket/"canvas-raster-prepare-private-dec13.rs").read_text()+"\n"+marker,1)
n=str(p.relative_to(root))
patch=list(difflib.unified_diff(s.splitlines(True),candidate.splitlines(True),fromfile="a/"+n,tofile="b/"+n))
module=p.parent.parent/"🦀️.rs"
s=module.read_text(); marker="    draw_checkerboard, queue_canvas_image_upload, queue_canvas_image_upload_sized,"
assert s.count(marker)==1
candidate=s.replace(marker, "    draw_checkerboard, prepare_canvas_raster_private, queue_canvas_image_upload, queue_canvas_image_upload_sized,",1)
n=str(module.relative_to(root))
patch.extend(difflib.unified_diff(s.splitlines(True),candidate.splitlines(True),fromfile="a/"+n,tofile="b/"+n))
(ticket/"canvas-raster-private-prepare-dec13.guarded.patch").write_text("".join(patch))
