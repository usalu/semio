import zipfile,pathlib
root=pathlib.Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END")
a=zipfile.ZipFile(root/"🗑️generated/wgpu-mounted-frame-cut-metadata-dec13.zip")
out=root/"🗑️generated/wgpu-mounted-frame-viewport-metadata-dec13.zip"
entries={n:a.read(n) for n in a.namelist()}
def edit(k, changes):
    hits=[n for n in entries if k in n and n.endswith(".rs")]
    assert len(hits)==1,(k,hits)
    n=hits[0]; s=entries[n].decode()
    for before,after in changes:
        assert s.count(before)==1,(k,before,s.count(before))
        s=s.replace(before,after,1)
    entries[n]=s.encode()
for n in entries:
    if n.endswith(".rs") and any(k in n for k in ["draw-list-and-retained-output/🦀", "frame-build/🦀", "frame-transaction/🦀", "app-runtime/🦀", "frame-into-step-and-frame/🦀"]):
        s=entries[n].decode().replace("physical_cut","raster_viewport")
        s=s.replace("Option<(u32, u32, u32)>","Option<semio_ui_draw_contract::DrawRasterViewport>" if "draw-list-and-retained-output/🦀" not in n else "Option<DrawRasterViewport>")
        entries[n]=s.encode()
edit("draw-list-and-retained-output/🦀",[
("pub struct DrawList {", "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct DrawRasterViewport {\n    pub physical: [u32; 2],\n    pub logical_bits: [u32; 2],\n    pub scale_bits: u32,\n}\n\npub struct DrawList {"),
("    /// 📐 Captured physical target width, height and device scale bits for this frame.", "    /// 📐 Captured device target and projection for this frame."),
("    /// 🧷 Binds the immutable physical target cut to this frame.", "    /// 🧷 Binds the immutable device viewport to this frame.")])
edit("🖍️draw/🏷️types/🦀",[
("    DrawLayer, DrawList, RasterKeepCursorV1,", "    DrawLayer, DrawList, DrawRasterViewport, RasterKeepCursorV1,")])
edit("frame-job/🦀",[
("    group_cut: Option<semio_ui_prepared::PreparedGroupPhysicalCut>,\n    phase:", "    group_cut: Option<semio_ui_prepared::PreparedGroupPhysicalCut>,\n    raster_viewport: Option<semio_ui_draw_contract::DrawRasterViewport>,\n    phase:"),
("preview_sequence: 0, group_cut: None, phase,", "preview_sequence: 0, group_cut: None, raster_viewport: None, phase,"),
(".with_physical_cut(self.group_cut.map(|cut| (cut.config.width, cut.config.height, cut.scale.to_bits())))", ".with_raster_viewport(self.raster_viewport)"),
("    pub fn poll_runtime_on_original_caller(&mut self,runtime:semio_renderer_wgpu_app_runtime::AppMailbox,inputs:FrameBuildInputs,presentation_generation:Generation,group_cut:Option<semio_ui_prepared::PreparedGroupPhysicalCut>,cx:&mut StepContext<'_>)->Result<Option<semio_renderer_wgpu_app_runtime::AppFramePresentation>,OriginalTurnFailure>{", """    pub fn poll_runtime_on_original_caller(&mut self,runtime:semio_renderer_wgpu_app_runtime::AppMailbox,inputs:FrameBuildInputs,presentation_generation:Generation,group_cut:Option<semio_ui_prepared::PreparedGroupPhysicalCut>,cx:&mut StepContext<'_>)->Result<Option<semio_renderer_wgpu_app_runtime::AppFramePresentation>,OriginalTurnFailure>{
        self.poll_runtime_with_raster_viewport(runtime,inputs,presentation_generation,group_cut,None,cx)
    }

    /// 📐 Admits a frame with its captured raster projection and physical cut.
    pub fn poll_runtime_with_raster_viewport(&mut self,runtime:semio_renderer_wgpu_app_runtime::AppMailbox,inputs:FrameBuildInputs,presentation_generation:Generation,group_cut:Option<semio_ui_prepared::PreparedGroupPhysicalCut>,raster_viewport:Option<semio_ui_draw_contract::DrawRasterViewport>,cx:&mut StepContext<'_>)->Result<Option<semio_renderer_wgpu_app_runtime::AppFramePresentation>,OriginalTurnFailure>{"""),
("self.poll_runtime_unit(&runtime,&inputs,presentation_generation,group_cut,cx)", "self.poll_runtime_unit(&runtime,&inputs,presentation_generation,group_cut,raster_viewport,cx)"),
("presentation_generation:Generation,group_cut:Option<semio_ui_prepared::PreparedGroupPhysicalCut>,cx:&mut StepContext<'_>)->Result<Option<semio_renderer_wgpu_app_runtime::AppFramePresentation>,OriginalTurnFailure>{\n        if cx.should_yield()", "presentation_generation:Generation,group_cut:Option<semio_ui_prepared::PreparedGroupPhysicalCut>,raster_viewport:Option<semio_ui_draw_contract::DrawRasterViewport>,cx:&mut StepContext<'_>)->Result<Option<semio_renderer_wgpu_app_runtime::AppFramePresentation>,OriginalTurnFailure>{\n        if cx.should_yield()"),
("                job.group_cut = group_cut;", "                job.group_cut = group_cut;\n                job.raster_viewport = raster_viewport.filter(|viewport| group_cut.is_some_and(|cut| viewport.physical == [cut.config.width, cut.config.height] && viewport.scale_bits == cut.scale.to_bits()));")])
edit("gpu-context-and-meshes/🦀",[
("    /// 🏞️ Creates an export device", """    /// 📐 Captures the exact projection and target used by raster rendering.
    pub fn prepared_raster_viewport(&self) -> Option<semio_ui_draw_contract::DrawRasterViewport> {
        if self.width == 0 || self.height == 0 || !self.dpr.is_finite() || self.dpr <= 0.0 || !self.logical_width.is_finite() || self.logical_width <= 0.0 || !self.logical_height.is_finite() || self.logical_height <= 0.0 { return None; }
        Some(semio_ui_draw_contract::DrawRasterViewport { physical: [self.width, self.height], logical_bits: [self.logical_width.to_bits(), self.logical_height.to_bits()], scale_bits: self.dpr.to_bits() })
    }

    /// 🏞️ Creates an export device""")])
edit("frame-generation-and-os-host/🦀",[
("            let group_cut = self.presenter.gpu.prepared_group_cut();", "            let group_cut = self.presenter.gpu.prepared_group_cut();\n            let raster_viewport = group_cut.and_then(|_| self.presenter.gpu.prepared_raster_viewport());"),
("frame_build.poll_runtime_on_original_caller(runtime, inputs, generation, group_cut, cx)", "frame_build.poll_runtime_with_raster_viewport(runtime, inputs, generation, group_cut, raster_viewport, cx)")])
edit("prepared-upload-and-present-steps/🦀",[
("        match cursor.phase {\n            PreparedGpuPresentPhase::EnsureTarget => {", """        let viewport = packet.draw().raster_viewport();
        if packet.overlay().is_some_and(|overlay| overlay.raster_viewport() != viewport) {
            return Err("prepared raster viewport differed between draw lists".into());
        }
        if let Some(viewport) = viewport {
            if packet.group_cut.is_none() || self.prepared_raster_viewport() != Some(viewport) {
                return Err("prepared raster viewport was stale".into());
            }
        }
        match cursor.phase {
            PreparedGpuPresentPhase::EnsureTarget => {""")])
edit("prepared-upload-and-present-steps/🦀",[
("    pub fn apply_prepared_upload_step(&mut self, packet: &PreparedRenderPacket, index: usize, candidate: RasterTextureWitness, expected: RasterTextureWitness) -> Result<bool, String> {", """    fn validate_prepared_viewport(&self, packet: &PreparedRenderPacket) -> Result<(), String> {
        if let Some(cut) = packet.group_cut {
            let current = self.prepared_group_cut().ok_or("prepared group policy was missing")?;
            if cut.config != current.config || cut.grant != current.grant || cut.scale.to_bits() != current.scale.to_bits() {
                return Err("prepared group physical cut was stale".into());
            }
        }
        let viewport = packet.draw().raster_viewport();
        if packet.overlay().is_some_and(|overlay| overlay.raster_viewport() != viewport) {
            return Err("prepared raster viewport differed between draw lists".into());
        }
        if let Some(viewport) = viewport {
            if packet.group_cut.is_none() || self.prepared_raster_viewport() != Some(viewport) {
                return Err("prepared raster viewport was stale".into());
            }
        }
        Ok(())
    }

    pub fn apply_prepared_upload_step(&mut self, packet: &PreparedRenderPacket, index: usize, candidate: RasterTextureWitness, expected: RasterTextureWitness) -> Result<bool, String> {
        self.validate_prepared_viewport(packet)?;"""),
("    pub fn begin_prepared_present(&mut self, packet: &PreparedRenderPacket, witness: RasterTextureWitness) -> Result<PreparedGpuPresentCursor, String> {", "    pub fn begin_prepared_present(&mut self, packet: &PreparedRenderPacket, witness: RasterTextureWitness) -> Result<PreparedGpuPresentCursor, String> {\n        self.validate_prepared_viewport(packet)?;"),
("""        if let Some(cut) = packet.group_cut {
            let current = self.prepared_group_cut().ok_or("prepared group policy was missing")?;
            if cut.config != current.config || cut.grant != current.grant || cut.scale.to_bits() != current.scale.to_bits() {
                return Err("prepared group physical cut was stale".into());
            }
        }
        let viewport = packet.draw().raster_viewport();
        if packet.overlay().is_some_and(|overlay| overlay.raster_viewport() != viewport) {
            return Err("prepared raster viewport differed between draw lists".into());
        }
        if let Some(viewport) = viewport {
            if packet.group_cut.is_none() || self.prepared_raster_viewport() != Some(viewport) {
                return Err("prepared raster viewport was stale".into());
            }
        }
        match cursor.phase {""", """        self.validate_prepared_viewport(packet)?;
        match cursor.phase {""")])
with zipfile.ZipFile(out,"w",compression=zipfile.ZIP_DEFLATED) as w:
    for n,data in entries.items(): w.writestr(n,data)
print(out)
