const fs = require('fs');
const file = process.argv[2];
let s = fs.readFileSync(file, 'utf8');
function replace(a,b) { if (s.split(a).length !== ((a.includes("terminal_frame_release_bytes") || a.includes("export-yield")) ? 3 : 2)) throw Error(`expected one anchor: ${a.slice(0,100)}`); s=s.replace(a,b); }
replace('use semio_plugin::__job::{OriginalTurnFailure, StepContext};', `use semio_plugin::__job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_plugin::__value::{RetirementDemand, ValueError};
#[path = "🖼️jpeg-owner/🦀️.rs"]
mod jpeg_owner;
use jpeg_owner::{JpegExportOwner, LayerIdentity};`);
replace('/// 🧵️ The retained export command publishes progress between cancellable preparation steps.', `#[derive(Clone, Copy)]
enum JpegPhase { Birth, Decoding, Painting, Retiring }

struct JpegWork { owner: JpegExportOwner, identity: LayerIdentity, phase: JpegPhase }

impl PngExport {
    fn jpeg_source(&self) -> Option<(LayerIdentity, &str)> {
        let draft = self.draft.as_ref()?;
        if !matches!(draft.image, Some(PendingPageImage::Decode(_))) { return None; }
        let source = draft.objects.get(draft.object)?.layers.get(draft.layer)?["image"]["src"].as_str()?;
        if !source.starts_with("data:image/jpeg;base64,") { return None; }
        Some((LayerIdentity { page: self.next, object: draft.object, layer: draft.layer }, source))
    }
}

/// 🧵️ The retained export command publishes progress between cancellable preparation steps.`);
replace('    pictures: Option<PngExport>,\n    images: Option<ImageExport>,','    pictures: Option<PngExport>,\n    jpeg: Option<JpegWork>,\n    images: Option<ImageExport>,');
replace('Self { tool, payload, maximum_items, pictures: None, images: None, text: None, svg: None, print: None }','Self { tool, payload, maximum_items, pictures: None, jpeg: None, images: None, text: None, svg: None, print: None }');
replace('    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }\n\n    fn step(&mut self, input: &ArtifactCommandInputs<\'_, A>, cx: &mut StepContext<\'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {', `    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, A>, copy: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(jpeg) = &self.jpeg {
            return match jpeg.phase {
                JpegPhase::Birth => Ok(JpegExportOwner::birth_demand().retained),
                JpegPhase::Decoding => {
                    let (identity, source) = self.pictures.as_ref().and_then(PngExport::jpeg_source).ok_or_else(|| ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "PDF JPEG layer disappeared"))?;
                    Ok(jpeg.owner.next_work_demand(identity, source)?.retained)
                }
                JpegPhase::Painting => Ok(RetirementDemand { depth: 1, ..Default::default() }),
                JpegPhase::Retiring => jpeg.owner.retirement_demand(copy),
            };
        }
        if self.pictures.as_ref().and_then(PngExport::jpeg_source).is_some() { return Ok(JpegExportOwner::birth_demand().retained); }
        Ok(RetirementDemand { depth: 1, ..Default::default() })
    }

    fn begin_close(&mut self) { if let Some(jpeg) = self.jpeg.as_mut() { jpeg.owner.begin_retirement(); } }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.jpeg.as_ref().map(|jpeg| jpeg.owner.retirement_demand(4096)).transpose()?.unwrap_or_default().copy_bytes) }
    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> { Ok(self.jpeg.as_ref().map(|jpeg| jpeg.owner.retirement_demand(copy)).transpose()?.unwrap_or_default().capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.jpeg.as_ref().map(|jpeg| jpeg.owner.retirement_demand(4096)).transpose()?.unwrap_or_default().release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.jpeg.as_ref().map(|jpeg| jpeg.owner.retirement_demand(4096)).transpose()?.unwrap_or_default().depth) }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        match self.jpeg.as_mut() {
            Some(jpeg) if !jpeg.owner.terminal_is_empty() => jpeg.owner.retire_step(cx),
            _ => Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }),
        }
    }
    fn terminal_is_empty(&self) -> bool { self.jpeg.as_ref().is_none_or(|jpeg| jpeg.owner.terminal_is_empty()) }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {`);
replace('        if cx.fuel_remaining() < 1 { return Ok(ArtifactCommandWorkStep::Pending { stage: "export-yield", preview: b"" }); }\n        cx.consume_fuel(1);', `        if cx.fuel_remaining() < 1 { return Ok(ArtifactCommandWorkStep::Pending { stage: "export-yield", preview: b"" }); }
        if self.jpeg.is_some() || self.pictures.as_ref().and_then(PngExport::jpeg_source).is_some() {
            if self.jpeg.is_none() {
                let (identity, _) = self.pictures.as_ref().and_then(PngExport::jpeg_source).ok_or_else(|| Fault::from("pdf-export-jpeg-source"))?;
                self.jpeg = Some(JpegWork { owner: JpegExportOwner::empty(identity), identity, phase: JpegPhase::Birth });
            }
            let jpeg = self.jpeg.as_mut().unwrap();
            match jpeg.phase {
                JpegPhase::Birth => {
                    let (identity, source) = self.pictures.as_ref().and_then(PngExport::jpeg_source).ok_or_else(|| Fault::from("pdf-export-jpeg-source"))?;
                    match jpeg.owner.birth(identity, source, cx) {
                        Ok(true) => jpeg.phase = JpegPhase::Decoding,
                        Ok(false) => {},
                        Err(mut failure) => { failure.primary = png_export_raster_fault(PageRasterError::ImageUnsupported).into(); return Err(failure); }
                    }
                }
                JpegPhase::Decoding => {
                    let (identity, source) = self.pictures.as_ref().and_then(PngExport::jpeg_source).ok_or_else(|| Fault::from("pdf-export-jpeg-source"))?;
                    match jpeg.owner.advance(identity, source, cx) {
                        Ok(true) => jpeg.phase = JpegPhase::Painting,
                        Ok(false) => {},
                        Err(mut failure) => { failure.primary = png_export_raster_fault(PageRasterError::ImageUnsupported).into(); return Err(failure); }
                    }
                }
                JpegPhase::Painting => {
                    let pictures = self.pictures.as_mut().ok_or_else(|| Fault::from("pdf-export-state"))?;
                    let draft = pictures.draft.as_mut().ok_or_else(|| Fault::from("pdf-export-jpeg-source"))?;
                    let source = draft.objects.get(draft.object).and_then(|object| object.layers.get(draft.layer)).and_then(|layer| layer["image"]["src"].as_str()).ok_or_else(|| Fault::from("pdf-export-jpeg-source"))?;
                    let image = jpeg.owner.result(jpeg.identity, source)?;
                    let Some(PendingPageImage::Decode(geometry)) = draft.image.as_mut() else { return Err(Fault::from("pdf-export-jpeg-source").into()) };
                    let (_, done) = geometry.advance(&mut draft.raster, image, PNG_IMAGE_STEP_CELLS);
                    cx.consume_fuel(1);
                    if done { jpeg.owner.begin_retirement(); jpeg.phase = JpegPhase::Retiring; }
                }
                JpegPhase::Retiring => {
                    cx.with_original_retirement(|cx| jpeg.owner.retire_step(cx))?;
                    if jpeg.owner.terminal_is_empty() {
                        let draft = self.pictures.as_mut().and_then(|pictures| pictures.draft.as_mut()).ok_or_else(|| Fault::from("pdf-export-jpeg-source"))?;
                        draft.image = None;
                        draft.layer += 1;
                        self.jpeg = None;
                    }
                }
            }
            return Ok(ArtifactCommandWorkStep::Progress { stage: "export-png", preview: b"" });
        }
        cx.consume_fuel(1);`);
fs.writeFileSync(process.argv[3], s);
