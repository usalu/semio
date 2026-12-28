//! 📥️ The tagged Raster wire moves its decoded fields through original operation turns.

use super::COMPONENT_PROTOCOL_SEMIO;
use crate::{RasterMutation, text::{RasterMutationDsl, RasterMutationImageDsl, RasterMutationOctets, move_plain_mutation}};
use dsl::original_receiving::converted::OriginalConvertedOperation;
use semio_framework_value::{
    NativeDecodeControl, RetainedAllocationEffect, RetainedCloneProgress, RetireOwned,
    RetirementDemand, ValueError, ValueRefusalKind,
};
use semio_s_artifact_raster_raster_model::{RasterImagePayload, RasterSelectionSpan};
use semio_s_artifact_raster_raster_mutations_pixels::{
    add_layer_asset::AddLayerAsset as AddAsset, apply_filter::ApplyFilter as Filter, fill_region::{FillRegion as Fill, RasterSeed}, erase_similar::EraseSimilar as Erase,
    fill_selection::FillSelection as SelectFill, gradient_fill::{GradientFill as Gradient, RasterGradient}, retouch_stroke::{RetouchStroke as Retouched, RasterRetouch, RasterRetouchPath}, paint_stroke::{PaintStroke as Stroke, RasterBrush, RasterStrokePoint,RasterStrokeSplit},
    write_pixel_region::WritePixelRegion as PixelWrite,
};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{
    SemioImageFrame, SemioImageMetadataEntry, SemioImageSnapshot,
};
use std::mem::{size_of, take};

#[path="selection.rs"]
mod selection;
use selection::Selection;

dsl::original_tagged_operation_receiving!(RasterMutationDsl, COMPONENT_PROTOCOL_SEMIO);
dsl::original_converted_operation_receiving!(RasterMutation);

#[derive(Default, RetireOwned)]
#[value(send_only)]
pub struct Conversion {
    frames: Vec<SemioImageFrame>,
    frame_pixels: Vec<u8>,
    image_icc: Vec<u8>,
    metadata: Vec<SemioImageMetadataEntry>,
    image: Option<SemioImageSnapshot>,
    points: Vec<RasterStrokePoint>,
    samples: Vec<u8>,
    runs: Vec<u8>,
    selection: Selection,
}

fn failed() -> ValueError { ValueError::invariant("Raster original conversion selected an absent field") }

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn output_demand() -> RetirementDemand { fixed(size_of::<Option<RasterMutationDsl>>() + size_of::<Option<RasterMutation>>()) }

fn vec_demand<T>(rows: &Vec<T>, count: usize) -> Result<RetirementDemand,ValueError> {
    if rows.capacity() >= count {
        return Ok(fixed(size_of::<T>()));
    }
    let capacity_bytes = count.checked_mul(size_of::<T>()).ok_or_else(failed)?;
    Ok(RetirementDemand { capacity_bytes, ..fixed(size_of::<Vec<T>>()) })
}

fn reserve<T>(rows: &mut Vec<T>, count: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<usize,ValueError> {
    if effect.actual().is_some() || !rows.is_empty() || rows.capacity()!=0 { return Err(failed()); }
    *effect.actual()=Some(0);
    rows.try_reserve_exact(count).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"Raster operation row allocation failed"))?;
    let bytes = rows.capacity().checked_mul(size_of::<T>()).ok_or_else(failed)?;
    *effect.actual()=Some(bytes);
    Ok(bytes)
}

/// 📄️ The most octets one conversion step moves into the received mutation.
const OCTET_RUN_BYTES: usize = 65_536;

/// 📏️ The octets the next step moves: what is left, as far as the turn's body and one run reach.
fn octet_run(output: &Vec<u8>, source: &RasterMutationOctets, body: usize) -> usize {
    source.len().saturating_sub(output.len()).min(body.clamp(1, OCTET_RUN_BYTES))
}

fn octets_demand(output: &Vec<u8>, source: &RasterMutationOctets, body: usize) -> Result<RetirementDemand, ValueError> {
    if output.capacity() < source.len() {
        return vec_demand(output, source.len());
    }
    Ok(fixed(octet_run(output, source, body)))
}

fn append_octets(output: &mut Vec<u8>, source: &RasterMutationOctets, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<usize, ValueError> {
    if output.capacity() < source.len() {
        return reserve(output, source.len(), effect);
    }
    let end = output.len() + octet_run(output, source, body);
    while output.len() < end {
        let page = source.page(output.len()).ok_or_else(failed)?;
        output.extend_from_slice(&page[..page.len().min(end - output.len())]);
    }
    Ok(0)
}

impl Conversion {
    fn pending_octets<'a>(&'a self, asset: &'a RasterMutationImageDsl) -> Option<(&'a Vec<u8>, &'a RasterMutationOctets)> {
        if let Some(frame) = asset.frames.get(self.frames.len()) {
            return (self.frames.capacity() >= asset.frames.len() && self.frame_pixels.len() < frame.rgba8.len())
                .then_some((&self.frame_pixels, &frame.rgba8));
        }
        if self.metadata.len() < asset.metadata.len() {
            return None;
        }
        asset.icc.as_ref().filter(|icc| self.image_icc.len() < icc.len()).map(|icc| (&self.image_icc, icc))
    }
}

fn stroke_count(dx: &[i64], dy: &[i64]) -> Result<usize,ValueError> {
    if dx.len()==dy.len() { Ok(dx.len()) }
    else { Err(ValueError::literal(ValueRefusalKind::InvalidValue,"Raster stroke needs one x and y per point")) }
}

fn selection_rows(input: &RasterMutationDsl) -> Option<&[RasterSelectionSpan]> {
    match input {
        RasterMutationDsl::PaintStroke { selection, .. }
        | RasterMutationDsl::FillRegion { selection, .. }
        | RasterMutationDsl::EraseSimilar { selection, .. }
        | RasterMutationDsl::ApplyFilter { selection, .. }
        | RasterMutationDsl::FillSelection { selection, .. }
        | RasterMutationDsl::GradientFill { selection, .. }
        | RasterMutationDsl::RetouchStroke { selection, .. } => selection.as_deref(),
        _=>None,
    }
}

/// 📥️ Converts a decoded cold command with the same bounded actions as original binary receiving.
pub(crate) fn receive_decoded_mutation(mirror: RasterMutationDsl) -> Result<RasterMutation, ValueError> {
    use semio_framework_pixels::{BlockingTurns, EffectTurns};
    use semio_framework_value::RetainedCloneGrant;
    use semio_s_artifact_raster_raster_model::{RASTER_OWNED_FIELD_BYTES, retire_raster_value_cold};

    let mut input = Some(mirror);
    let mut state = Conversion::default();
    let mut output = None;
    let mut progress = |_| true;
    let mut native = NativeDecodeControl::new_retained(&mut progress);
    let body = RASTER_OWNED_FIELD_BYTES;
    let result = (|| {
        while output.is_none() {
            let demand = RasterMutation::conversion_demand(&state, &input, body)?;
            let work = RasterMutation::conversion_work_demand(&state, &input, body)?;
            let grant = RetainedCloneGrant {
                maximum_items: 1,
                maximum_copy_bytes: demand.copy_bytes,
                maximum_capacity_bytes: demand.capacity_bytes,
                maximum_release_bytes: demand.release_bytes,
                maximum_depth: demand.depth,
            };
            native.admit_turn_capacity(grant.maximum_capacity_bytes)?;
            let receipt = BlockingTurns::new(work).turn(grant, |effect| {
                RasterMutation::convert_step(&mut state, &mut input, &mut output, body, &mut native, effect)
            })??;
            if receipt == RetainedCloneProgress::default() && output.is_none() {
                return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "quoted Raster operation conversion made no progress"));
            }
        }
        Ok(())
    })();
    let closed = retire_raster_value_cold((state, input));
    if let Err(error) = result.and(closed) {
        retire_raster_value_cold(output)?;
        return Err(error);
    }
    output.ok_or_else(failed)
}

impl OriginalConvertedOperation for RasterMutation {
    type Mirror = RasterMutationDsl;
    type Conversion = Conversion;

    fn conversion_demand(state:&Conversion,input:&Option<RasterMutationDsl>,body:usize)->Result<RetirementDemand,ValueError>{
        use RasterMutationDsl::*;
        let input = input.as_ref().ok_or_else(failed)?;
        if let Some(source) = selection_rows(input).filter(|_|!state.selection.ready()) {
            return state.selection.demand(source.len());
        }
        match input {
            AddLayerAsset { .. } if state.image.is_some() => {
                let mut demand = RasterImagePayload::owned_birth_demands();
                demand.copy_bytes = demand.copy_bytes.checked_add(output_demand().copy_bytes).ok_or_else(failed)?;
                Ok(demand)
            }
            AddLayerAsset { asset, .. } => {
                if let Some((output, source)) = state.pending_octets(asset) {
                    return octets_demand(output, source, body);
                }
                if state.frames.len() < asset.frames.len() {
                    return vec_demand(&state.frames, asset.frames.len());
                }
                if state.metadata.len() < asset.metadata.len() {
                    return vec_demand(&state.metadata, asset.metadata.len());
                }
                Ok(fixed(size_of::<Option<SemioImageSnapshot>>() + size_of::<Vec<SemioImageFrame>>() + size_of::<Vec<SemioImageMetadataEntry>>() + size_of::<Vec<u8>>()))
            }
            PaintStroke { dx, dy, .. } => {
                let count=stroke_count(dx,dy)?;
                if state.points.len()<count { vec_demand(&state.points,count) } else { Ok(output_demand()) }
            }
            WritePixelRegion { samples, runs, .. } => {
                if state.samples.len() < samples.len() {
                    octets_demand(&state.samples, samples, body)
                } else if state.runs.len() < runs.len() {
                    octets_demand(&state.runs, runs, body)
                } else {
                    Ok(output_demand())
                }
            }
            _=>Ok(output_demand()),
        }
    }

    fn conversion_work_demand(state:&Conversion,input:&Option<RasterMutationDsl>,_:usize)->Result<u64,ValueError>{
        let input=input.as_ref().ok_or_else(failed)?;
        if let Some(source) = selection_rows(input).filter(|_| !state.selection.ready()) {
            return state.selection.work(source.len());
        }
        if let RasterMutationDsl::WritePixelRegion { samples, runs, .. } = input {
            if state.samples.len() < samples.len() {
                if state.samples.capacity() >= samples.len() {
                    return samples.lookup_work(state.samples.len())?.checked_add(1).ok_or_else(failed);
                }
            } else if state.runs.len() < runs.len() && state.runs.capacity() >= runs.len() {
                return runs.lookup_work(state.runs.len())?.checked_add(1).ok_or_else(failed);
            }
        }
        if let RasterMutationDsl::AddLayerAsset { asset, .. } = input {
            if state.image.is_some() {
                return Ok(RasterImagePayload::owned_birth_work());
            }
            if let Some((output, source)) = state.pending_octets(asset) {
                if output.capacity() >= source.len() {
                    return source.lookup_work(output.len())?.checked_add(1).ok_or_else(failed);
                }
            }
        }
        Ok(1)
    }

    fn convert_step(
        state:&mut Conversion,input:&mut Option<RasterMutationDsl>,output:&mut Option<Self>,body:usize,
        _native:&mut NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>,
    )->Result<RetainedCloneProgress,ValueError>{
        use RasterMutationDsl::*;
        let demand=Self::conversion_demand(state,input,body)?;
        let work=Self::conversion_work_demand(state,input,body)?;
        let mutation=input.as_mut().ok_or_else(failed)?;
        if let Some(source)=selection_rows(mutation).filter(|_|!state.selection.ready()){
            return state.selection.step(source,effect);
        }
        if let AddLayerAsset { asset_id, .. } = mutation {
            if state.image.is_some() {
                let Some((asset,mut progress))=RasterImagePayload::from_owned_in(&mut state.image,effect)? else {return Ok(Default::default());};
                *output=Some(Self::AddLayerAsset(AddAsset { asset_id:take(asset_id),asset }));
                progress.copied_bytes=demand.copy_bytes;
                return Ok(progress);
            }
        }
        if !effect.performed(work)? { return Ok(Default::default()); }
        let mut progress=RetainedCloneProgress {copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
        match mutation {
            AddLayerAsset { asset, .. } => {
                if let Some(frame) = asset.frames.get(state.frames.len()) {
                    if state.frames.capacity() < asset.frames.len() {
                        progress.retained_capacity_bytes = reserve(&mut state.frames, asset.frames.len(), effect)?;
                    } else if state.frame_pixels.len() < frame.rgba8.len() {
                        progress.retained_capacity_bytes = append_octets(&mut state.frame_pixels, &frame.rgba8, body, effect)?;
                    } else {
                        state.frames.push(SemioImageFrame { delay_ms: frame.delay_ms, rgba8: take(&mut state.frame_pixels) });
                    }
                } else if state.metadata.len() < asset.metadata.len() {
                    if state.metadata.capacity() < asset.metadata.len() {
                        progress.retained_capacity_bytes = reserve(&mut state.metadata, asset.metadata.len(), effect)?;
                    } else {
                        let entry = &mut asset.metadata[state.metadata.len()];
                        state.metadata.push(SemioImageMetadataEntry { key: take(&mut entry.key), value: take(&mut entry.value) });
                    }
                } else if let Some(icc) = asset.icc.as_ref().filter(|icc| state.image_icc.len() < icc.len()) {
                    progress.retained_capacity_bytes = append_octets(&mut state.image_icc, icc, body, effect)?;
                } else {
                    let icc = asset.icc.as_ref().map(|_| take(&mut state.image_icc));
                    state.image = Some(asset.take_snapshot(take(&mut state.frames), take(&mut state.metadata), icc));
                }
            }
            PaintStroke { layer_id,target,tool,size,hardness,opacity,color,dx,dy,original,opens,pressures,pressure_size,pressure_opacity,.. } => {
                let count=stroke_count(dx,dy)?;
                if pressures.as_ref().is_some_and(|values|values.len()!=count) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"Raster stroke needs one pressure per point")); }
                let index=state.points.len();
                if demand.capacity_bytes!=0 {
                    progress.retained_capacity_bytes=reserve(&mut state.points,count,effect)?;
                } else if index<count {
                    let [x,y]=state.points.last().map_or([0,0],RasterStrokePoint::steps);
                    state.points.push(RasterStrokePoint::from_steps(x.saturating_add(dx[index]),y.saturating_add(dy[index])).with_pressure(pressures.as_ref().map_or(255,|values|u32::try_from(values[index]).unwrap_or(u32::MAX))));
                } else {
                    let brush=RasterBrush { size:*size,hardness:*hardness,opacity:*opacity,color:take(color),pressure_size:pressure_size.unwrap_or(false),pressure_opacity:pressure_opacity.unwrap_or(false) };
                    *output=Some(Self::PaintStroke(Stroke {
                        layer_id:take(layer_id),target:take(target),tool:take(tool),brush,
                        points:take(&mut state.points),selection:state.selection.take(),
                        split:take(original).map(|original|RasterStrokeSplit { original,opens:opens.unwrap_or(false) }),
                    }));
                }
            }
            FillRegion { layer_id,target,x,y,tolerance,color,.. } => {
                *output=Some(Self::FillRegion(Fill {
                    layer_id:take(layer_id),target:take(target),seed:RasterSeed {x:*x,y:*y},
                    tolerance:*tolerance,color:take(color),selection:state.selection.take(),
                }));
            }
            EraseSimilar { layer_id,target,x,y,tolerance,contiguous,.. } => {
                *output=Some(Self::EraseSimilar(Erase {
                    layer_id:take(layer_id),target:take(target),seed:RasterSeed {x:*x,y:*y},
                    tolerance:*tolerance,contiguous:*contiguous,selection:state.selection.take(),
                }));
            }
            ApplyFilter { layer_id,filter,params,.. } => {
                *output=Some(Self::ApplyFilter(Filter {
                    layer_id:take(layer_id),filter:take(filter),params:std::mem::replace(params,semio_framework_value::DslValue::Null),selection:state.selection.take(),
                }));
            }
            FillSelection { layer_id,target,color,.. } => {
                *output=Some(Self::FillSelection(SelectFill {
                    layer_id:take(layer_id),target:take(target),color:take(color),selection:state.selection.take(),
                }));
            }
            GradientFill { layer_id,target,gradient,.. } => {
                *output=Some(Self::GradientFill(Gradient {
                    layer_id:take(layer_id),target:take(target),
                    gradient:RasterGradient { shape:take(&mut gradient.shape),start:gradient.start,end:gradient.end,stops:take(&mut gradient.stops),dither:gradient.dither,opacity:gradient.opacity },
                    selection:state.selection.take(),
                }));
            }
            RetouchStroke { layer_id,retouch,stroke,.. } => {
                *output=Some(Self::RetouchStroke(Retouched {
                    layer_id:take(layer_id),
                    retouch:RasterRetouch { kind:take(&mut retouch.kind),offset:retouch.offset,range:take(&mut retouch.range) },
                    stroke:RasterRetouchPath { points:take(&mut stroke.points),size:stroke.size,hardness:stroke.hardness,strength:stroke.strength },
                    selection:state.selection.take(),
                }));
            }
            WritePixelRegion { layer_id,target,x,y,width,height,samples,runs } => {
                if state.samples.len() < samples.len() {
                    progress.retained_capacity_bytes = append_octets(&mut state.samples, samples, body, effect)?;
                } else if state.runs.len() < runs.len() {
                    progress.retained_capacity_bytes = append_octets(&mut state.runs, runs, body, effect)?;
                } else {
                    *output=Some(Self::WritePixelRegion(PixelWrite {
                        layer_id:take(layer_id),target:take(target),x:*x,y:*y,width:*width,height:*height,
                        samples:take(&mut state.samples),runs:take(&mut state.runs),
                    }));
                }
            }
            _=>{
                *output=Some(move_plain_mutation(input.take().ok_or_else(failed)?));
            }
        }
        Ok(progress)
    }
}
