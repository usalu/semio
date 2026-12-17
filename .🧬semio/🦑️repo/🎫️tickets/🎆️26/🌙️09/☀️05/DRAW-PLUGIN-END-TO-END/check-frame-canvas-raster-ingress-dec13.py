from pathlib import Path
p=Path(__file__).parent
s=(p/"🗑️generated/canvas-ingress-parse-3.rs").read_text()
a=s.index("AppFrameTransactionPhase::RasterUploads => {")
b=s.index("if let Some(upload) = semio_ui_wgpu_paint::take_ui_image_upload()",a)
branch=s[a:b]
assert "self.private_canvas_rasters.as_mut()" in branch
assert "partial.resource_input.as_mut()" in branch
assert branch.index("batch.take_next()") < branch.index("input.try_admit_frame_raster_producer(producer)") < branch.index("batch.restore_last(producer)")
assert "PENDING_RASTER_STATE" not in branch and "queue_canvas_image_upload" not in branch
assert "cursor.private_canvas_rasters.take()" in s
assert s.count("owner.close_step(cx), grant, owner.terminal_is_empty()") >= 1
print("private ingress ordering, resource ownership, failure restoration and no global queue verified")
