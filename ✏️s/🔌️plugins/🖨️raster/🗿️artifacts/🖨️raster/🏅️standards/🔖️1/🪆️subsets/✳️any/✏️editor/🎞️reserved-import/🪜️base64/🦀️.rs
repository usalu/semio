//! 🪜️ Original structured text and strict base64 output stay retained across bounded turns.
use semio_framework_io_base64::Base64ControlError;
use semio_framework_job::{OriginalConstructionAdmission,OriginalConstructionDemand,OriginalTurnFailure,StepContext,admit_original_construction_settled};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkPoll,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::RetainedCloneClose};
use semio_framework_value::{RetirementPollExit,retirement::{RetireOwned,RetirementCursor,RetirementStep,record_retirement_work}};
use std::mem::size_of;

#[path = "🥞️psd/🦀️.rs"]
mod psd;

#[path = "📏️image-storage/🦀️.rs"]
pub mod image_storage;
#[path = "🎨️colour/🦀️.rs"]
mod colour;
#[path = "🧭️exif/🦀️.rs"]
mod exif_scan;

/// 🧩️ Decoded image and its corresponding layer, ready for retained import.
pub type Candidate = (String, Option<semio_s_artifact_raster_raster_model::SemioImageSnapshot>, semio_s_artifact_raster_raster_model::RasterLayerNode);

/// ⚠️ Explains the losses of a flattened PSD import in the chosen locale.
pub fn psd_flatten_warning(locale:&str)->&'static str{if locale.starts_with("de"){"PSD als zusammengesetztes Bild importiert. Ebenen und Farbprofil wurden nicht übernommen."}else if locale.starts_with("en"){"PSD imported as a flattened image. Layers and colour profile were not preserved."}else{"PSD imported as a flattened image. Layers and colour profile were not preserved. | PSD als zusammengesetztes Bild importiert. Ebenen und Farbprofil wurden nicht übernommen."}}

/// 📦️ The largest encoded image a retained import decodes.
pub const MAXIMUM_ENCODED_BYTES: usize = 64 * 1024 * 1024;
/// 🚧️ What a person is told about an image above [`MAX_IMAGE_PIXELS`].
const PIXEL_LIMIT_REFUSAL: &str = "Images above 16,777,216 pixels (width × height) cannot be imported. Scale the image down and pick it again. | Bilder über 16.777.216 Pixel (Breite × Höhe) können nicht importiert werden. Verkleinere das Bild und wähle es erneut aus.";

/// 🗣️ Replaces a decoder's pixel-limit diagnostic with the notice that names the limit.
fn decoder_refusal_text(message:&'static str)->&'static str{match message{"PNG pixel limit exceeded"|"JPEG pixel limit exceeded"|"GIF dimensions exceed limit"|"BMP pixel limit exceeded"|"TIFF pixel limit exceeded"|"WebP pixel limit exceeded"=>PIXEL_LIMIT_REFUSAL,other=>other}}

/// 🏷️ The fault code of each unsupported image variant, keyed by how its decoder's English sentence begins.
const UNSUPPORTED_REFUSAL_CODES:[(&str,&str);23]=[("PSD data is malformed or truncated","raster.import.psd-invalid"),("PSD compression is unsupported","raster.import.psd-compression"),("PSD format is unsupported","raster.import.psd-format"),("PSD exceeds its import limit","raster.import.psd-limit"),("Animated WebP","raster.import.webp-animated"),("Only still WebP","raster.import.webp-video-frame"),("This WebP alpha compression","raster.import.webp-alpha-compression"),("This lossless WebP","raster.import.webp-prefix-groups"),("BMP with embedded","raster.import.bmp-compression"),("Only BMP with","raster.import.bmp-depth"),("This BMP header version","raster.import.bmp-header"),("BigTIFF","raster.import.tiff-big"),("CMYK TIFF","raster.import.tiff-cmyk"),("Multi-page TIFF","raster.import.tiff-pages"),("Only TIFF with 8 or 16 bits","raster.import.tiff-depth"),("Only grey, RGB","raster.import.tiff-color"),("TIFF with floating point","raster.import.tiff-samples"),("TIFF with separate colour planes","raster.import.tiff-planar"),("TIFF with the old LZW","raster.import.tiff-old-lzw"),("This TIFF compression","raster.import.tiff-compression"),("This TIFF predictor","raster.import.tiff-layout"),("This kind of colour profile","raster.import.profile-unsupported"),("The colour profile in this image","raster.import.profile-damaged")];
/// 🔎️ The fault code under which a decoder refusal is told.
fn refusal_code(message:&str)->&'static str{UNSUPPORTED_REFUSAL_CODES.iter().find(|(start,_)|message.starts_with(start)).map_or("raster.import.png",|(_,code)|code)}
pub fn base64_refusal(error:&Base64ControlError)->ValueError{let(kind,message)=match error{Base64ControlError::Codec(_)=>(ValueRefusalKind::InvalidValue,"Raster original base64 codec refused its source"),Base64ControlError::InputRange=>(ValueRefusalKind::InvalidValue,"Raster original base64 range is invalid"),Base64ControlError::OutputLimit=>(ValueRefusalKind::OwnershipLimit,"Raster original base64 output exceeds its limit"),Base64ControlError::Cancelled=>(ValueRefusalKind::Canceled,"Raster original base64 was cancelled")};ValueError::literal(kind,message)}


#[derive(Debug)]
pub enum CodecFailure{Base64(Base64ControlError),Png(semio_framework_pixels::png_decoding::PngDecodeError),Psd(semio_framework_pixels::png_decoding::PngDecodeError)}
impl CodecFailure{
 fn kind(&self)->&'static str{use semio_framework_io_base64::Base64Error as E;match self{Self::Base64(Base64ControlError::Codec(E::InvalidLength))=>"invalidLength",Self::Base64(Base64ControlError::Codec(E::InvalidByte{..}))=>"invalidByte",Self::Base64(Base64ControlError::Codec(E::InvalidPadding))=>"invalidPadding",Self::Base64(Base64ControlError::Codec(E::NonCanonicalTrailingBits))=>"nonCanonicalTrailingBits",Self::Base64(Base64ControlError::InputRange)=>"inputRange",Self::Base64(Base64ControlError::OutputLimit)=>"outputLimit",Self::Base64(Base64ControlError::Cancelled)=>"cancelled",Self::Png(semio_framework_pixels::png_decoding::PngDecodeError::Invalid(_))|Self::Psd(semio_framework_pixels::png_decoding::PngDecodeError::Invalid(_))=>"invalid",Self::Png(semio_framework_pixels::png_decoding::PngDecodeError::Incomplete)|Self::Psd(semio_framework_pixels::png_decoding::PngDecodeError::Incomplete)=>"incomplete",Self::Png(semio_framework_pixels::png_decoding::PngDecodeError::Cancelled)|Self::Psd(semio_framework_pixels::png_decoding::PngDecodeError::Cancelled)=>"cancelled",Self::Png(semio_framework_pixels::png_decoding::PngDecodeError::WorkLimit)|Self::Psd(semio_framework_pixels::png_decoding::PngDecodeError::WorkLimit)=>"workLimit",Self::Png(semio_framework_pixels::png_decoding::PngDecodeError::AllocationFailed)|Self::Psd(semio_framework_pixels::png_decoding::PngDecodeError::AllocationFailed)=>"allocationFailed"}}
}
impl semio_framework_job::OriginalDomainFailure for CodecFailure{
 fn domain_code(&self)->&str{match self{Self::Base64(_)=>"raster.import.base64",Self::Png(semio_framework_pixels::png_decoding::PngDecodeError::Invalid(message))|Self::Psd(semio_framework_pixels::png_decoding::PngDecodeError::Invalid(message))=>refusal_code(message),Self::Png(_)=>"raster.import.png",Self::Psd(_)=>"raster.import.psd"}}
 fn domain_message(&self)->&str{match self{Self::Png(semio_framework_pixels::png_decoding::PngDecodeError::Invalid(message))|Self::Psd(semio_framework_pixels::png_decoding::PngDecodeError::Invalid(message))=>message,Self::Png(_)=>"Original PNG decoding refused",Self::Psd(_)=>"Original PSD decoding refused",Self::Base64(_)=>"Original base64 decoding refused"}}
 fn domain_retained_progress(&self)->RetainedCloneProgress{Default::default()}
}
impl semio_framework_job::OriginalDomainProjection for CodecFailure{
 fn projection_view(&self,path:&[usize])->Result<semio_framework_job::OriginalDomainView<'_>,ValueError>{use semio_framework_job::OriginalDomainView as V;use semio_framework_io_base64::Base64Error as E;match path{[]=>Ok(V::IntrinsicObject(4)),[0]=>Ok(V::Text(match self{Self::Base64(_)=>"base64",Self::Png(_)=>"png",Self::Psd(_)=>"psd"})),[1]=>Ok(V::Text(self.kind())),[2]=>match self{Self::Base64(Base64ControlError::Codec(E::InvalidByte{index,..}))=>Ok(V::UInt(*index as u64)),Self::Png(semio_framework_pixels::png_decoding::PngDecodeError::Invalid(message))|Self::Psd(semio_framework_pixels::png_decoding::PngDecodeError::Invalid(message))=>Ok(V::Text(message)),_=>Ok(V::IntrinsicNull)},[3]=>match self{Self::Base64(Base64ControlError::Codec(E::InvalidByte{byte,..}))=>Ok(V::UInt(*byte as u64)),_=>Ok(V::IntrinsicNull)},_=>Err(ValueError::invariant("Raster codec failure projection ordinal changed"))}}
 fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{if path.is_empty(){["codec","kind","detail","byte"].get(index).copied().ok_or_else(||ValueError::invariant("Raster codec failure projection key changed"))}else{Err(ValueError::invariant("Raster codec failure projection path changed"))}}
}
pub struct CodecFailureRetirement(Option<CodecFailure>);
impl RetireOwned for CodecFailure{
 type RetirementCursor=CodecFailureRetirement;
 fn retirement_seed(self)->Self::RetirementCursor{CodecFailureRetirement(Some(self))}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<CodecFailureRetirement>())}
 fn controlled_retirement_supported()->bool{true}
}
impl CodecFailureRetirement{
 fn close_step(&mut self,_:usize,effect:&mut RetainedAllocationEffect<'_>)->RetirementStep{
  if self.0.is_none(){return RetirementStep::Complete(0)}
  let demand=self.next_demand(0).expect("inline codec failure demand");
  if effect.maximum_work_units()==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand){return RetirementStep::BudgetExhausted}
  let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};
  self.0=None;
  RetirementStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)
 }
}
impl RetirementCursor for CodecFailureRetirement{
 semio_framework_value::native_retirement_reply!();
 fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{
  let present=usize::from(self.0.is_some());
  Ok(RetirementDemand{copy_bytes:present*size_of::<Option<CodecFailure>>(),depth:present,..Default::default()})
 }
 fn next_computational_work(&self,_:usize)->Result<u64,ValueError>{Ok(u64::from(self.0.is_some()))}
 fn terminal_is_empty(&self)->bool{self.0.is_none()}
 fn next_work_byte_demand(&self)->Result<usize,ValueError>{Ok(self.next_demand(0)?.copy_bytes)}
 fn next_birth_bytes(&self,_:usize)->Option<usize>{Some(0)}
 fn next_close_byte_demand(&self)->Option<usize>{Some(0)}
 fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(usize::from(self.0.is_some()))}
 fn terminal_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
}
pub use semio_plugin_retained_command::base64_ingress::Base64Ingress;

#[cfg(test)]
mod tests{
 use super::*;
 use semio_plugin::artifact_app_laws::OriginalWorkFixture;
 #[test]
 fn original_byte_source_is_exposed_only_after_funded_admission(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("../🧪️structured-wire/image-cases.json")).unwrap();let (_,image,_)=semio_s_artifact_raster_raster_io::raster_image_layer_and_asset(cases["cases"][0]["base64"].as_str().unwrap()).unwrap();let mut source=image.frames[0].rgba8.clone();let pointer=source.as_ptr();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut ingress=Base64Ingress::default();
  caller.work_turn(grant,0,|cx|{assert!(!ingress.begin_bytes(&mut source,cx)?);Ok(())}).unwrap();assert_eq!(source.as_ptr(),pointer);assert!(ingress.output().is_none());
  for _ in 0..1000{if ingress.output().is_some(){break}caller.work_turn(grant,4096,|cx|{ingress.begin_bytes(&mut source,cx)?;Ok(())}).unwrap()}assert!(source.is_empty());assert_eq!(ingress.output().unwrap().as_ptr(),pointer);
  for _ in 0..10000{if ingress.empty(){break}caller.work_turn(grant,4096,|cx|{let demand=ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?;if !ingress.construction.terminal_is_empty(){ingress.construction.close_step(cx)?;return Ok(())}semio_framework_job::close_original_effect_step(cx,demand,|effect|ingress.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap()}assert!(ingress.empty());caller.finish();
 }
 #[test]
 fn shared_ingress_enforces_caller_output_limit(){
  use semio_plugin::retained_command::base64_ingress::Base64Ingress as SharedIngress;
  let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut ingress=SharedIngress::default();let mut source=String::from("QUJD");
  caller.work_turn(grant,4096,|cx|{assert!(ingress.begin_at(&mut source,0,cx)?);Ok(())}).unwrap();
  for _ in 0..100{if ingress.failure.is_some(){break}let _=caller.work_turn(grant,4096,|cx|{ingress.step(cx,2,base64_refusal)?;Ok(())});}
  assert!(matches!(ingress.failure.as_ref(),Some(Base64ControlError::OutputLimit)));
  for _ in 0..10000{if ingress.empty(){break}caller.work_turn(grant,4096,|cx|{let d=ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?;if !ingress.construction.terminal_is_empty(){ingress.construction.close_step(cx)?;return Ok(())}semio_framework_job::close_original_effect_step(cx,d,|effect|ingress.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap()}assert!(ingress.empty());caller.finish();
 }
 #[test]
 fn original_base64_source_survives_finite_work_and_funded_close(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("../🧪️structured-wire/image-cases.json")).unwrap();let mut source=cases["cases"][0]["base64"].as_str().unwrap().to_owned();let pointer=source.as_ptr();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut ingress=Base64Ingress::default();
  caller.work_turn(grant,0,|cx|{assert!(!ingress.begin(&mut source,cx)?);Ok(())}).unwrap();assert_eq!(source.as_ptr(),pointer);assert!(!ingress.started());
  caller.work_turn(grant,4096,|cx|{assert!(ingress.begin(&mut source,cx)?);Ok(())}).unwrap();assert!(ingress.started());assert!(source.is_empty());assert!(ingress.source().unwrap().as_ptr()==pointer);
  for _ in 0..10000{if ingress.output().is_some(){break}caller.work_turn(grant,4096,|cx|{ingress.step(cx,MAXIMUM_ENCODED_BYTES,base64_refusal)?;Ok(())}).unwrap()}assert_eq!(&ingress.output().unwrap()[..8],&[137,80,78,71,13,10,26,10]);let pointer=ingress.output().unwrap().as_ptr();let mut png=PngIngress::default();caller.work_turn(grant,4096,|cx|{png.step(ingress.output_mut().unwrap(),cx)?;Ok(())}).unwrap();assert_eq!(png.job.as_ref().unwrap().source().as_ptr(),pointer);let before=png.job.as_ref().unwrap().progress();caller.work_turn(grant,0,|cx|{assert!(!png.step(ingress.output_mut().unwrap(),cx)?);Ok(())}).unwrap();assert_eq!(png.job.as_ref().unwrap().progress(),before);for _ in 0..200000{if png.phase==5{break}caller.work_turn(grant,4096,|cx|{png.step(ingress.output_mut().unwrap(),cx)?;Ok(())}).unwrap()}assert_eq!(png.phase,5);assert_eq!(png.job.as_ref().unwrap().source().as_ptr(),pointer);let row=&cases["cases"][0];assert_eq!(png.image.as_ref().unwrap().pixels,vec![10,20,30,255]);assert_eq!(serde_json::to_value(png.metadata.as_ref().unwrap()).unwrap(),row["metadata"]);let pixel_pointer=png.image.as_ref().unwrap().pixels.as_ptr();let mut builder=RasterCandidateBuilder::default();let mut candidate=None;for _ in 0..10000{if candidate.is_some(){break}caller.work_turn(grant,4096,|cx|{builder.step(&mut png,&mut candidate,cx)?;Ok(())}).unwrap()}let image=candidate.as_ref().unwrap().1.as_ref().unwrap();assert_eq!(image.frames[0].rgba8.as_ptr(),pixel_pointer);let(_,oracle,_)=semio_s_artifact_raster_raster_io::raster_image_layer_and_asset(row["base64"].as_str().unwrap()).unwrap();assert_eq!(image,&oracle);assert_eq!(image.metadata.len(),2);assert_eq!(image.metadata[1].value,"café");let mut candidate_retirement=RetainedCloneClose::default();for _ in 0..10000{if candidate.is_none()&&candidate_retirement.is_empty(){break}caller.work_turn(grant,4096,|cx|{let d=candidate_retirement.next_owner_demands::<Candidate>(candidate.is_some(),&None,cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,d,|effect|{if !candidate_retirement.is_empty(){return candidate_retirement.step_granted(effect.grant().maximum_copy_bytes,effect)}let turn=candidate_retirement.begin_granted(&mut candidate,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into),work:turn.work})})?;Ok(())}).unwrap()}assert!(candidate.is_none()&&candidate_retirement.is_empty());for _ in 0..10000{if builder.empty(){break}caller.work_turn(grant,4096,|cx|{let demand=builder.close_demands(cx.retained_grant().maximum_copy_bytes)?;if !builder.construction.terminal_is_empty(){builder.construction.close_step(cx)?;return Ok(())}semio_framework_job::close_original_effect_step(cx,demand,|effect|builder.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap()}assert!(builder.empty());caller.work_turn(grant,0,|cx|{let demand=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}semio_framework_job::close_original_effect_step(cx,demand,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();assert_eq!(png.job.as_ref().unwrap().source().as_ptr(),pointer);for _ in 0..10000{if png.empty(){break}caller.work_turn(grant,4096,|cx|{let demand=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}semio_framework_job::close_original_effect_step(cx,demand,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap()}assert!(png.empty());
  for _ in 0..10000{if ingress.empty(){break}caller.work_turn(grant,4096,|cx|{let demand=ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?;if !ingress.construction.terminal_is_empty(){ingress.construction.close_step(cx)?;return Ok(())}semio_framework_job::close_original_effect_step(cx,demand,|effect|ingress.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap()}assert!(ingress.empty());caller.finish();
 }
 #[test]
 fn png_import_takes_bounded_steps_and_closes_when_stopped_between_them(){
  let law:serde_json::Value=serde_json::from_str(include_str!("🧪️turn-budget/fixture.json")).unwrap();
  let n=|key:&str|law[key].as_u64().unwrap() as usize;
  let side=n("side") as u32;
  let pixels:Vec<u8>=(0..side*side).flat_map(|at|[(at%side) as u8,(at/side) as u8,(at%7) as u8,255]).collect();
  let png_bytes=semio_framework_pixels::encode_png_rgba8(side,side,&pixels).unwrap();
  let grant=semio_framework_value::RetainedCloneGrant{maximum_items:n("itemsPerStep"),maximum_copy_bytes:n("copyBytesPerStep"),..OriginalWorkFixture::stock()};
  for stop_after in [usize::MAX,n("stopAfterSteps")]{
   let mut caller=OriginalWorkFixture::new();let mut png=PngIngress::default();let mut source=Some(png_bytes.clone());let mut steps=0;
   while png.phase!=5&&steps<stop_after{
    caller.work_turn(grant,n("fuelPerStep") as u64,|cx|png.step(&mut source,cx).map(|_|())).unwrap();
    steps+=1;assert!(steps<=n("maximumSteps"),"{steps} steps");
   }
   assert_eq!(png.phase==5,stop_after==usize::MAX);
   for _ in 0..100_000{
    if png.empty(){break}
    caller.work_turn(grant,4096,|cx|{
     if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}
     let demand=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;
     semio_framework_job::close_original_effect_step(cx,demand,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;
     Ok(())
    }).unwrap();
   }
   assert!(png.empty());caller.finish();
  }
 }
 #[test]
 fn original_png_refuses_impossible_capacity_and_waits_for_a_fresh_grant(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️structured-wire/image-cases.json")).unwrap();
  let row=&fixture["cases"][0];
  let capacity=row["rgbaAllocationBytes"].as_u64().unwrap() as usize;
  let mut source=Some(semio_framework_io_base64::base64_standard_decode(row["base64"].as_str().unwrap()).unwrap());
  let pointer=source.as_ref().unwrap().as_ptr();
  let mut caller=OriginalWorkFixture::new();
  let grant=OriginalWorkFixture::stock();
  let mut png=PngIngress::default();
  for _ in 0..128{
   if png.job.as_ref().is_some_and(|job|job.progress().phase=="allocation"){break}
   caller.work_turn(grant,4096,|cx|png.step(&mut source,cx).map(|_|())).unwrap();
  }
  let job=png.job.as_ref().unwrap();
  assert_eq!(job.progress().phase,"allocation");
  assert_eq!(job.next_capacity_byte_demand().unwrap(),capacity);
  let below=semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:capacity-1,..grant};
  caller.work_turn(below,4096,|cx|{
   assert!(!png.step(&mut source,cx)?);
   Ok(())
  }).unwrap();
  let mut sequence=0;
  let mut progress=RetainedCloneProgress::default();
  let mut cx=StepContext::new(semio_framework_job::OperationId(991),semio_framework_job::Generation(17),semio_framework_job::StepBudget::new(4096,u64::MAX,below),semio_framework_job::root_cancel_token(),||Some(1),&mut sequence,&mut progress);
  let failure=png.step(&mut source,&mut cx).unwrap_err();
  assert_eq!(cx.retained_progress(),RetainedCloneProgress::default());
  assert_eq!(failure.primary_value().unwrap().kind,ValueRefusalKind::OwnershipLimit);
  assert_eq!(png.job.as_ref().unwrap().source().as_ptr(),pointer);
  assert_eq!(png.job.as_ref().unwrap().next_capacity_byte_demand().unwrap(),capacity);
  for _ in 0..128{
   if png.empty(){break}
   caller.work_turn(grant,4096,|cx|{
    if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}
    let demand=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;
    semio_framework_job::close_original_effect_step(cx,demand,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;
    Ok(())
   }).unwrap();
  }
  assert!(png.empty());
  caller.finish();

  let width=row["width"].as_u64().unwrap() as u32;
  let height=row["height"].as_u64().unwrap() as u32;
  let pixels:Vec<u8>=serde_json::from_value(row["rgba"].clone()).unwrap();
  let image=RasterImage{width,height,pixels:pixels.clone()};
  let mut encoder=semio_framework_pixels::png_encoding::PngEncodeJob::new(image).unwrap();
  while !encoder.advance().unwrap().done{}
  let decoded=semio_framework_pixels::decode_png(&encoder.into_result().unwrap().data).unwrap();
  assert_eq!((decoded.width,decoded.height,decoded.pixels),(width,height,pixels));
 }
 #[test]
 fn original_png_constructor_refusal_preserves_source_and_transfer_receipt(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("../🧪️structured-wire/png-constructor-cases.json")).unwrap();
  for row in cases["cases"].as_array().unwrap(){
   let mut source=Some(serde_json::from_value::<Vec<u8>>(row["bytes"].clone()).unwrap());
   let pointer=source.as_ref().unwrap().as_ptr();
   let grant=OriginalWorkFixture::stock();
   let mut caller=OriginalWorkFixture::new();
   let mut png=PngIngress::default();
   let progress=caller.work_turn(grant,4096,|cx|{
    png.step(&mut source,cx).unwrap_err();
    Ok(cx.retained_progress())
   }).unwrap();
   assert_eq!(source.as_ref().unwrap().as_ptr(),pointer);
   assert!(png.job.is_none());
   assert!(png.construction.failure_untaken());
   assert!(matches!(png.failure.as_ref(),Some(PngDecodeError::Invalid(message)) if *message==row["message"].as_str().unwrap()),"{:?}",png.failure);
   let transferred=2*size_of::<Option<Vec<u8>>>()+size_of::<PngDecodeInput>();
   assert!(progress.copied_bytes>=transferred);
   for _ in 0..128 {
    if png.construction.terminal_is_empty(){break}
    caller.work_turn(grant,4096,|cx|png.construction.close_step(cx).map(|_|())).unwrap();
   }
   assert!(png.construction.terminal_is_empty());
   caller.finish();
  }
 }
 #[test]
 fn original_png_cancellation_retains_source_until_funded_close(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("../🧪️structured-wire/image-cases.json")).unwrap();let mut source=Some(semio_framework_io_base64::base64_standard_decode(cases["cases"][0]["base64"].as_str().unwrap()).unwrap());let pointer=source.as_ref().unwrap().as_ptr();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut png=PngIngress::default();caller.work_turn(grant,4096,|cx|{png.step(&mut source,cx)?;Ok(())}).unwrap();assert!(source.is_none());assert_eq!(png.job.as_ref().unwrap().source().as_ptr(),pointer);png.job.as_mut().unwrap().cancel();caller.work_turn(grant,0,|cx|{let d=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}semio_framework_job::close_original_effect_step(cx,d,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();assert_eq!(png.job.as_ref().unwrap().source().as_ptr(),pointer);for _ in 0..10000{if png.empty(){break}caller.work_turn(grant,4096,|cx|{let d=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}semio_framework_job::close_original_effect_step(cx,d,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap()}assert!(png.empty());caller.finish();
 }

 thread_local!{static DECODER_CLOCK_READS:std::cell::Cell<usize>=const{std::cell::Cell::new(usize::MAX)};static DECODER_CLOCK_TICK:std::cell::Cell<u64>=const{std::cell::Cell::new(1)};static DECODER_CLOCK_EXPIRED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
 fn decoder_expiring_clock()->Option<u64>{DECODER_CLOCK_READS.with(|left|match left.get(){0=>{left.set(usize::MAX);DECODER_CLOCK_EXPIRED.with(|expired|expired.set(true));None}n=>{if n!=usize::MAX{left.set(n-1)}Some(DECODER_CLOCK_TICK.with(|tick|{tick.set(tick.get()+1000);tick.get()}))}})}
 #[test]
 fn interrupted_image_decoder_admission_settles_before_using_the_original_input(){
  use semio_framework_job::{OperationId,Generation};
  let policy:serde_json::Value=serde_json::from_str(include_str!("🧪️turn-budget/decoder-deadline.json")).unwrap();
  let png_rows:serde_json::Value=serde_json::from_str(include_str!("../🧪️structured-wire/image-cases.json")).unwrap();
  let jpeg_rows:serde_json::Value=serde_json::from_str(include_str!("../../🎮️commands/📥️import-png/🧪️tests/formats.json")).unwrap();
  for (format,row) in [("png",&png_rows["cases"][0]),("jpeg",&jpeg_rows["cases"][0])]{
   let encoded=semio_framework_io_base64::base64_standard_decode(row["base64"].as_str().unwrap()).unwrap();
   let mut witnessed=false;
   for reads in 0..=policy["clockSweep"].as_u64().unwrap() as usize{
    DECODER_CLOCK_READS.with(|left|left.set(usize::MAX));
    let grant=OriginalWorkFixture::stock();
    let mut caller=OriginalWorkFixture::with_source(OperationId(84000+reads as u64),Generation(1),grant,decoder_expiring_clock,1<<40,1<<20);
    let mut png=PngIngress::default();let mut source=Some(encoded.clone());let pointer=source.as_ref().unwrap().as_ptr();
    DECODER_CLOCK_EXPIRED.with(|expired|expired.set(false));DECODER_CLOCK_READS.with(|left|left.set(reads));
    let first=caller.turn(grant,|cx|png.step(&mut source,cx));
    DECODER_CLOCK_READS.with(|left|left.set(usize::MAX));
    let candidate=if format=="png"{png.job.as_ref().map(|job|job.source())}else{png.jpeg.as_ref().map(|job|job.source())};
    let interrupted=DECODER_CLOCK_EXPIRED.with(|expired|expired.get())&&first.is_ok()&&candidate.is_some()&&!png.decoder_ready&&!png.construction.terminal_is_empty();
    if let Some(error)=first.err(){caller.retire_owned(error,grant)}
    if interrupted{
     witnessed=true;let candidate=candidate.unwrap();assert_eq!(candidate.as_ptr(),pointer);assert_eq!(candidate,encoded.as_slice());assert!(source.is_none());
     for _ in 0..128{if png.decoder_ready{break}caller.turn(grant,|cx|png.step(&mut source,cx)).unwrap();}
     assert!(png.decoder_ready,"{format} cut {reads} must settle its original candidate");
     let same=if format=="png"{png.job.as_ref().unwrap().source()}else{png.jpeg.as_ref().unwrap().source()};
     assert_eq!(same.as_ptr(),pointer);assert_eq!(same,encoded.as_slice());
     for _ in 0..200000{if png.ready(){break}caller.work_turn(grant,4096,|cx|png.step(&mut source,cx).map(|_|())).unwrap();}
     assert!(png.ready(),"{format} cut {reads} did not finish");
     let image=png.image.as_ref().unwrap();let expected:Vec<u8>=serde_json::from_value(row["rgba"].clone()).unwrap();let tolerance=row.get("tolerance").and_then(|v|v.as_u64()).unwrap_or(0) as u8;
     assert_eq!((u64::from(image.width),u64::from(image.height)),(row["width"].as_u64().unwrap(),row["height"].as_u64().unwrap()));
     assert_eq!(image.pixels.len(),expected.len());assert!(image.pixels.iter().zip(&expected).all(|(a,b)|a.abs_diff(*b)<=tolerance));
    }
    for _ in 0..10000{
     if png.empty()&&png.construction.terminal_is_empty(){break}
     caller.work_turn(grant,4096,|cx|{if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}let demand=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();
    }
    assert!(png.empty()&&png.construction.terminal_is_empty());caller.finish();
    if witnessed{break}
   }
   assert!(witnessed,"the {format} sweep must observe a real interrupted candidate");
  }
 }
 #[test]
 fn original_jpeg_orientation_and_gif_first_frame_match_the_third_party_law(){
  let law:serde_json::Value=serde_json::from_str(include_str!("../../🎮️commands/📥️import-png/🧪️tests/formats.json")).unwrap();
  let extended:serde_json::Value=serde_json::from_str(include_str!("../../🎮️commands/📥️import-png/🧪️tests/extended-formats.json")).unwrap();
  for row in law["cases"].as_array().unwrap().iter().chain(extended["cases"].as_array().unwrap()){
   let mut source=Some(semio_framework_io_base64::base64_standard_decode(row["base64"].as_str().unwrap()).unwrap());
   let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut png=PngIngress::default();
   for _ in 0..200000{if png.ready(){break}caller.work_turn(grant,4096,|cx|png.step(&mut source,cx).map(|_|())).unwrap();}
   assert!(png.ready(),"{}",row["name"]);
   let image=png.image.as_ref().unwrap();
   assert_eq!((u64::from(image.width),u64::from(image.height)),(row["width"].as_u64().unwrap(),row["height"].as_u64().unwrap()),"{}",row["name"]);
   let expected:Vec<u8>=serde_json::from_value(row["rgba"].clone()).unwrap();let tolerance=row["tolerance"].as_u64().unwrap() as u8;
   assert_eq!(image.pixels.len(),expected.len(),"{}",row["name"]);
   assert!(image.pixels.iter().zip(&expected).all(|(actual,expected)|actual.abs_diff(*expected)<=tolerance),"{}",row["name"]);
   for _ in 0..10000{if png.empty(){break}caller.work_turn(grant,4096,|cx|{if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}let demand=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();}
   assert!(png.empty());caller.finish();
  }
 }
 #[test]
 fn original_codec_domain_keeps_invalid_byte_and_denied_publication(){
  use semio_framework_io_base64::Base64Error;use semio_framework_job::{OriginalDomainReservation,OriginalDomainView,OriginalTurnPrimary,admit_original_domain_failure};let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let corpus:serde_json::Value=serde_json::from_str(include_str!("../🧪️structured-wire/image-cases.json")).unwrap();let row=&corpus["errors"][0];let expected_index=row["index"].as_u64().unwrap()as usize;let expected_byte=row["byte"].as_u64().unwrap()as u8;let mut frame=OriginalDomainReservation::<CodecFailure>::new();let mut ingress=Base64Ingress::default();let mut source=row["text"].as_str().unwrap().to_owned();let pointer=source.as_ptr();caller.work_turn(grant,4096,|cx|{assert!(frame.prepare(cx)?);assert!(ingress.begin(&mut source,cx)?);Ok(())}).unwrap();
  for _ in 0..100{if frame.pending(){break}caller.work_turn(grant,4096,|cx|{frame.with_body(cx,|same,_|ingress.step(same,MAXIMUM_ENCODED_BYTES,base64_refusal).map(|_|()))?;Ok(())}).unwrap()}assert!(frame.pending());assert!(matches!(ingress.failure.as_ref(),Some(Base64ControlError::Codec(Base64Error::InvalidByte{index,byte})) if *index==expected_index&&*byte==expected_byte));let mut capture_denied=grant;capture_denied.maximum_items=0;caller.work_turn(capture_denied,4096,|cx|{assert!(!frame.capture_original(cx,||CodecFailure::Base64(ingress.failure.take().unwrap()))?);Ok(())}).unwrap();assert!(ingress.failure.is_some()&&frame.pending_original().is_none());caller.work_turn(grant,4096,|cx|{assert!(frame.capture_original(cx,||CodecFailure::Base64(ingress.failure.take().unwrap()))?);Ok(())}).unwrap();assert!(matches!(frame.pending_original(),Some(CodecFailure::Base64(Base64ControlError::Codec(Base64Error::InvalidByte{index,byte}))) if *index==expected_index&&*byte==expected_byte));assert!(ingress.source().unwrap().as_ptr()==pointer);let identity=frame.allocation_identity();let mut denied=grant;denied.maximum_items=0;caller.work_turn(denied,4096,|cx|{assert!(admit_original_domain_failure(&mut frame,cx)?.is_none());Ok(())}).unwrap();assert_eq!(frame.allocation_identity(),identity);assert!(frame.pending());let mut output=None;caller.work_turn(grant,4096,|cx|{output=admit_original_domain_failure(&mut frame,cx)?;Ok(())}).unwrap();let failure=output.unwrap();let OriginalTurnPrimary::Domain(domain)=&failure.primary else{panic!("exact Raster codec domain")};assert!(matches!(domain.projection().projection_view(&[0,1]).unwrap(),OriginalDomainView::Text(kind) if kind==row["kind"].as_str().unwrap()));assert!(matches!(domain.projection().projection_view(&[0,2]).unwrap(),OriginalDomainView::UInt(value) if value==expected_index as u64));assert!(matches!(domain.projection().projection_view(&[0,3]).unwrap(),OriginalDomainView::UInt(value) if value==expected_byte as u64));caller.retire_owned(failure,grant);assert!(frame.terminal_is_empty());for _ in 0..10000{if ingress.empty(){break}caller.work_turn(grant,4096,|cx|{let d=ingress.close_demands(cx.retained_grant().maximum_copy_bytes)?;if !ingress.construction.terminal_is_empty(){ingress.construction.close_step(cx)?;return Ok(())}semio_framework_job::close_original_effect_step(cx,d,|effect|ingress.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap()}assert!(ingress.empty());caller.finish();
 }

 #[test]
 fn webp_orientation_scan_keeps_original_until_funded_and_matches_sharp(){
  let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🕸️webp/📥️decode/🧪️tests/🧫️fixtures/exif.json")).unwrap();
  for row in law["rows"].as_array().unwrap(){
   let data:Vec<u8>=serde_json::from_value(row["data"].clone()).unwrap();let mut source=Some(data);let pointer=source.as_ref().unwrap().as_ptr();let mut png=PngIngress::default();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();
   for axis in 0..3{let mut denied=grant;match axis{0=>denied.maximum_items=0,1=>denied.maximum_copy_bytes=0,_=>denied.maximum_depth=0}caller.work_turn(denied,4096,|cx|{assert!(!png.step(&mut source,cx)?);Ok(())}).unwrap();assert_eq!(source.as_ref().unwrap().as_ptr(),pointer);assert!(png.webp_source.is_none());assert!(!png.webp_exif.done());}
   let mut batch=grant;batch.maximum_items=8;batch.maximum_copy_bytes=8;caller.work_turn(batch,4096,|cx|{let before=cx.retained_grant();let fuel=cx.fuel_remaining();assert!(!png.step(&mut source,cx)?);let after=cx.retained_grant();assert_eq!(before.maximum_items-after.maximum_items,8);assert_eq!(before.maximum_copy_bytes-after.maximum_copy_bytes,8);assert_eq!(fuel-cx.fuel_remaining(),8);Ok(())}).unwrap();assert_eq!(source.as_ref().unwrap().as_ptr(),pointer);assert!(png.webp_source.is_some());assert!(!png.webp_orientation_ready);
   let mut replacement=Some(source.as_ref().unwrap().clone());caller.work_turn(grant,4096,|cx|{assert!(png.step(&mut replacement,cx).is_err());Ok(())}).unwrap();
   for _ in 0..200000{if png.ready(){break}caller.work_turn(grant,4096,|cx|png.step(&mut source,cx).map(|_|())).unwrap();}
   let image=png.image.as_ref().expect("WebP output");let expected:Vec<u8>=serde_json::from_value(row["rgba"].clone()).unwrap();assert_eq!((u64::from(image.width),u64::from(image.height)),(row["width"].as_u64().unwrap(),row["height"].as_u64().unwrap()));assert_eq!(image.pixels,expected);
   for _ in 0..10000{if png.empty(){break}caller.work_turn(grant,4096,|cx|{if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}let demand=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();}assert!(png.empty());caller.finish();
  }
 }

}

use semio_framework_pixels::{editing::MAX_IMAGE_PIXELS,Orientation,RasterImage,encoded_orientation,tiff_orientation,jpeg_decoding::{JpegDecodeError,JpegDecodeInput,JpegDecodeJob},png_decoding::{PngDecodeJob,PngDecodeInput,PngDecodeError,PngDecodedProperties}};
use semio_framework_pixels_gif::{GifDecodeError,GifDecodeInput,GifDecodeJob};
use semio_framework_pixels_decode_turn::{DecodeError,DecodeInput,DecodeMachine,ResumableDecode};
use semio_framework_pixels_bmp::BmpDecodeJob;
use semio_framework_pixels_tiff::TiffDecodeJob;
use semio_framework_pixels_webp::{WebpDecodeJob,WebpExifChunks};

fn png_refusal(error:&PngDecodeError)->ValueError{match error{PngDecodeError::Invalid(message) if *message=="PSD exceeds its import limit"=>ValueError::literal(ValueRefusalKind::OwnershipLimit,*message),PngDecodeError::Invalid(message)=>ValueError::literal(ValueRefusalKind::InvalidValue,decoder_refusal_text(*message)),PngDecodeError::Incomplete=>ValueError::invariant("Raster original PNG is incomplete"),PngDecodeError::Cancelled=>ValueError::literal(ValueRefusalKind::Canceled,"Raster original PNG was cancelled"),PngDecodeError::WorkLimit=>ValueError::literal(ValueRefusalKind::WorkLimit,"Raster original PNG exhausted its work grant"),PngDecodeError::AllocationFailed=>ValueError::literal(ValueRefusalKind::AllocationFailed,"Raster original PNG allocation failed")}}

#[derive(Default)]
pub struct PngIngress{
 pub construction:OriginalConstructionAdmission,
 pub job:Option<PngDecodeJob>,pub properties:Option<PngDecodedProperties>,pub metadata:Option<Vec<(String,String)>>,pub image:Option<RasterImage>,pub failure:Option<PngDecodeError>,phase:u8,decoder_ready:bool,retirement:RetainedCloneClose,
 psd:psd::PsdIngress,jpeg:Option<JpegDecodeJob>,gif:Option<GifDecodeJob>,bmp:Option<BmpDecodeJob>,tiff:Option<TiffDecodeJob>,webp:Option<WebpDecodeJob>,webp_exif:WebpExifChunks,webp_source:Option<(usize,usize)>,webp_orientation_ready:bool,orientation:Orientation,orientation_scan:exif_scan::ExifScan,orientation_pair:usize,orientation_pending:usize,orientation_done:Option<()>,stored:Option<RasterImage>,upright:Option<Vec<u8>>,colour:colour::ColourStage,
}
impl PngIngress{
 pub fn started(&self)->bool{self.job.is_some()||self.foreign()}
 fn foreign(&self)->bool{self.psd.selected()||self.jpeg.is_some()||self.gif.is_some()||self.bmp.is_some()||self.tiff.is_some()||self.webp.is_some()}
 pub fn ready(&self)->bool{self.phase==5&&!self.colour.pending()}
 pub fn diagnostic(&self)->String{match self.job.as_ref(){Some(job)=>{let p=job.progress();format!("phase={} decode={}:{} /{} pixels={} /{} work={} last_work={} last_progress={:?} done={} crc={} demand=({:?},{:?},{:?}) metadata_demand={:?} metadata_work={} metadata_progress={:?} properties={} metadata={} image={}",self.phase,p.phase,p.bytes,p.total_bytes,p.pixels,p.total_pixels,p.work,job.last_turn_work(),job.last_turn_progress(),p.done,job.crc_bytes_remaining(),job.next_copy_byte_demand(),job.next_capacity_byte_demand(),job.next_depth_demand(),job.text_metadata_demands(),job.text_metadata_last_work(),job.text_metadata_last_progress(),self.properties.is_some(),self.metadata.is_some(),self.image.is_some())},None=>format!("phase={} job=none",self.phase)}}
 pub fn step(&mut self,bytes:&mut Option<Vec<u8>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if let Some(error)=self.failure.as_ref(){return Err(png_refusal(error).into())}
  if !self.decoder_ready&&self.webp.is_none()&&self.webp_source.is_some()&&bytes.as_deref().map(|data|(data.as_ptr() as usize,data.len()))!=self.webp_source{return Err(ValueError::invariant("Raster WebP source changed during metadata scan").into())}
  if self.phase==5{return if self.colour.pending(){self.convert_colour(cx)}else{Ok(true)}}
  if self.phase==8{return self.scan_png_orientation(cx)}
  if matches!(self.phase,6|7|9){return self.orient(cx)}
  if self.job.is_none()&&!self.foreign(){if let Some(source)=bytes.as_deref(){self.inspect_profile(source)?;}}
  if !self.decoder_ready{
   if self.foreign()||self.job.is_none()&&bytes.as_deref().is_some_and(still_image_signature){let ready=self.begin_foreign(bytes,cx)?;self.decoder_ready=ready;return Ok(false)}
   if self.job.is_none()&&bytes.is_none(){return Err(ValueError::invariant("Raster PNG bytes are absent").into())}
   let copy=size_of::<PngDecodeJob>()+size_of::<PngDecodeInput>();
   let ready=admit_original_construction_settled(cx,&mut self.construction,&mut self.job,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{
    let input=PngDecodeInput{data:bytes.take().unwrap(),max_pixels:MAX_IMAGE_PIXELS,max_bytes:MAXIMUM_ENCODED_BYTES,max_chunks:65536};
    let result=match PngDecodeJob::new(input){Ok(job)=>Ok((job,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),Err((error,input))=>{*bytes=Some(input.data);let primary=png_refusal(&error);self.failure=Some(error);Err(primary.with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:2*size_of::<Option<Vec<u8>>>()+size_of::<PngDecodeInput>(),..Default::default()}))}};
    RetainedWorkOutcome{result,work:1}
   })?;self.decoder_ready=ready;
   return Ok(false);
  }
  if self.foreign(){return self.step_foreign(cx)}
  if cx.fuel_remaining()==0{return Ok(false)}
  let mut grant=cx.retained_grant();
  let job=self.job.as_ref().unwrap();
  let quoted:Result<RetirementDemand,PngDecodeError>=(||Ok(match self.phase{
   0=>RetirementDemand{copy_bytes:job.next_copy_byte_demand()?,capacity_bytes:job.next_capacity_byte_demand()?,depth:job.next_depth_demand()?,..Default::default()},
   1=>RetirementDemand{copy_bytes:size_of::<PngDecodedProperties>(),depth:1,..Default::default()},
   2=>PngDecodeJob::text_metadata_birth_demands(),
   3=>job.text_metadata_demands()?,
   4=>RetirementDemand{copy_bytes:if self.metadata.is_none(){size_of::<Vec<(String,String)>>()+size_of::<Option<Vec<(String,String)>>>()}else{size_of::<RasterImage>()+size_of::<Option<RasterImage>>()},depth:1,..Default::default()},
   _=>return Err(PngDecodeError::Incomplete),
  }))();let demand=match quoted{Ok(demand)=>demand,Err(error)=>{let primary=png_refusal(&error);self.failure=Some(error);return Err(primary.into())}};
  if self.phase==0{
   if demand.capacity_bytes>cx.original_turn_ceiling().0.maximum_capacity_bytes{
    return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"Raster PNG decode allocation exceeds the capacity of any turn").into());
   }
   if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(false)}
   let crc_bytes=job.crc_bytes_remaining();
   if demand.capacity_bytes==0&&matches!(job.progress().phase,"inflating"|"filtering"|"pixels"){
    grant.maximum_capacity_bytes=0;
   }else if crc_bytes!=0{
    grant.maximum_items=grant.maximum_items.min(crc_bytes);
    grant.maximum_capacity_bytes=0;
   }else{
    grant.maximum_items=grant.maximum_items.min(1);
   }
   let cancel=cx.borrowed_original_cancel_token()?;
   let now=cx.clock_source();
   let deadline=cx.deadline_us();
   let job=self.job.as_mut().unwrap();
   let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|job.advance_while(effect,&mut ||!cancel.is_cancelled_now()&&now().is_some_and(|instant|instant<deadline)))? else{return Ok(false)};
   cx.consume_work(performed);
   match result{
    Ok((progress,receipt))=>{cx.consume_retained(receipt)?;if progress.done{self.phase=1;}},
    Err(error)=>{cx.consume_retained(job.last_turn_progress())?;let primary=png_refusal(&error);self.failure=Some(error);return Err(primary.into());}
   }
   return Ok(false)
  }
  let mut output=None;
  admit_original_construction_settled(cx,&mut self.construction,&mut output,OriginalConstructionDemand{items:1,copy_bytes:demand.copy_bytes,capacity_bytes:demand.capacity_bytes,release_bytes:demand.release_bytes,depth:demand.depth},1,|scope,_|{
   let grant=scope.retained_grant();let job=self.job.as_mut().unwrap();let mut work=1;
   let result:Result<RetainedCloneProgress,PngDecodeError>=match self.phase{
    1=>job.decoded_properties().map(|properties|{self.properties=Some(properties);self.phase=2;RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}}),
    2=>job.begin_text_metadata(MAXIMUM_ENCODED_BYTES,grant).map(|receipt|{if receipt.is_some(){self.phase=3}receipt.unwrap_or_default()}),
    3=>match job.advance_text_metadata(grant){Ok((done,receipt))=>{work=job.text_metadata_last_work();if done{self.phase=4}Ok(receipt)},Err(error)=>{work=job.text_metadata_last_work();Err(error)}},
    4=>{if self.metadata.is_none(){job.take_text_metadata(grant).map(|value|{if let Some((rows,receipt))=value{self.metadata=Some(rows);self.phase=8;let mut receipt=receipt;receipt.copied_bytes+=size_of::<Option<Vec<(String,String)>>>();receipt}else{RetainedCloneProgress::default()}})}else{job.take_result(grant).map(|value|{if let Some((image,receipt))=value{if self.orientation==Orientation::NoTransforms{self.image=Some(image);self.phase=5;}else{self.stored=Some(image);self.phase=6;}let mut receipt=receipt;receipt.copied_bytes+=size_of::<Option<RasterImage>>();receipt}else{RetainedCloneProgress::default()}})}},
    _=>unreachable!(),
   };
   let progress=match result{Ok(receipt)=>receipt,Err(error)=>{self.failure=Some(error);if self.phase==3{job.text_metadata_last_progress()}else{RetainedCloneProgress::default()}}};
   RetainedWorkOutcome{result:Ok(((),progress)),work:work.into()}
  })?;
  if let Some(error)=self.failure.as_ref(){return Err(png_refusal(error).into())}
  Ok(self.ready())
 }
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.retirement.is_empty(){return self.retirement.demands(body)}if !self.psd.empty(){return self.psd.close_demands(body)}if self.job.is_some(){return self.retirement.next_owner_demands::<PngDecodeJob>(true,&None,body)}if self.metadata.is_some(){return self.retirement.next_owner_demands::<Vec<(String,String)>>(true,&None,body)}if self.image.is_some(){return self.retirement.next_owner_demands::<RasterImage>(true,&None,body)}if self.jpeg.is_some(){return self.retirement.next_owner_demands::<JpegDecodeJob>(true,&None,body)}if self.gif.is_some(){return self.retirement.next_owner_demands::<GifDecodeJob>(true,&None,body)}if self.bmp.is_some(){return self.retirement.next_owner_demands::<BmpDecodeJob>(true,&None,body)}if self.tiff.is_some(){return self.retirement.next_owner_demands::<TiffDecodeJob>(true,&None,body)}if self.webp.is_some(){return self.retirement.next_owner_demands::<WebpDecodeJob>(true,&None,body)}if self.stored.is_some(){return self.retirement.next_owner_demands::<RasterImage>(true,&None,body)}if self.upright.is_some(){return self.retirement.next_owner_demands::<Vec<u8>>(true,&None,body)}Ok(Default::default())}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if !self.retirement.is_empty(){return self.retirement.step_granted(body,effect)}
  if !self.psd.empty(){return self.psd.close_step(body,effect)}
  let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
   macro_rules! retire{($field:ident)=>{if self.$field.is_some(){return Ok(self.retirement.begin_granted(&mut self.$field,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}};}
   retire!(job);retire!(metadata);retire!(image);retire!(jpeg);retire!(gif);retire!(bmp);retire!(tiff);retire!(webp);retire!(stored);retire!(upright);Ok(RetainedCloneStep::Complete(Default::default()))
  })();
  RetirementPollExit::settle(effect,result)
 }
 pub fn empty(&self)->bool{self.job.is_none()&&self.metadata.is_none()&&self.image.is_none()&&self.psd.empty()&&self.jpeg.is_none()&&self.gif.is_none()&&self.bmp.is_none()&&self.tiff.is_none()&&self.webp.is_none()&&self.stored.is_none()&&self.upright.is_none()&&self.retirement.is_empty()}
 fn refuse(&mut self,error:PngDecodeError)->OriginalTurnFailure{let primary=png_refusal(&error);self.failure=Some(error);primary.into()}
 fn scan_png_orientation(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.fuel_remaining()==0{return Ok(false)}
  let grant=cx.retained_grant();let demand=RetirementDemand{copy_bytes:1,depth:1,..Default::default()};
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(false)}
  let block=self.job.as_ref().ok_or_else(||ValueError::invariant("Raster PNG decoder is absent"))?.exif_block().map_err(|error|png_refusal(&error))?.unwrap_or(&[]);
  let cancel=cx.borrowed_original_cancel_token()?;let now=cx.clock_source();let deadline=cx.deadline_us();let limit=grant.maximum_items.min(grant.maximum_copy_bytes).min(64);let scan=&mut self.orientation_scan;
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<(bool,usize,usize),ValueError>{
   let(mut items,mut bytes,mut done)=(0,0,false);
   while items<limit&&!cancel.is_cancelled_now()&&now().is_some_and(|instant|instant<deadline)&&effect.remaining_work_units()?>0{
    if !effect.performed(1)?{return Err(ValueError::invariant("Raster PNG EXIF work exceeded its grant"))}
    let(complete,read)=scan.step(block);items+=1;bytes+=read;if complete{done=true;break}
   }
   Ok((done,items,bytes))
  })? else{return Ok(false)};
  cx.consume_work(performed);let(done,items,bytes)=result?;
  if items!=0{cx.consume_retained(RetainedCloneProgress{copied_items:items,copied_bytes:bytes,..Default::default()})?;}
  if done{self.orientation=self.orientation_scan.orientation();self.phase=4;}
  Ok(false)
 }
 fn scan_webp_orientation(&mut self,data:&[u8],cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  let identity=(data.as_ptr() as usize,data.len());
  if self.webp_source.is_some_and(|source|source!=identity){return Err(ValueError::invariant("Raster WebP source changed during metadata scan").into())}
  if cx.fuel_remaining()==0{return Ok(())}
  let grant=cx.retained_grant();let demand=RetirementDemand{copy_bytes:1,depth:1,..Default::default()};
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(())}
  let cancel=cx.borrowed_original_cancel_token()?;let now=cx.clock_source();let deadline=cx.deadline_us();let limit=grant.maximum_items.min(grant.maximum_copy_bytes).min(64);
  let(chunks,scan,source)=(&mut self.webp_exif,&mut self.orientation_scan,&mut self.webp_source);
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<(bool,usize,usize),ValueError>{
   let(mut items,mut bytes,mut done)=(0,0,false);
   while items<limit&&!cancel.is_cancelled_now()&&now().is_some_and(|instant|instant<deadline)&&effect.remaining_work_units()?>0{
    if !effect.performed(1)?{return Err(ValueError::invariant("Raster WebP EXIF work exceeded its grant"))}
    *source=Some(identity);
    let(complete,read)=if !chunks.done(){let(done,read)=chunks.step(data);(done&&chunks.range().is_none(),read)}else{let(start,end)=chunks.range().ok_or_else(||ValueError::invariant("Raster WebP EXIF range is absent"))?;scan.step(&data[start..end])};
    items+=1;bytes+=read;if complete{done=true;break}
   }
   Ok((done,items,bytes))
  })? else{return Ok(())};
  cx.consume_work(performed);let(done,items,bytes)=result?;
  if items!=0{cx.consume_retained(RetainedCloneProgress{copied_items:items,copied_bytes:bytes,..Default::default()})?;}
  if done{self.orientation=self.orientation_scan.orientation();self.webp_orientation_ready=true;}
  Ok(())
 }
 /// 🖼️ Moves a completed private PSD image into the ordinary image candidate lane.
 fn finish_psd(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let header=self.psd.header.ok_or_else(||ValueError::invariant("PSD header is absent"))?;
  let copy=size_of::<Option<semio_s_artifact_stdio_psd::PsdRawImage>>()+size_of::<Option<RasterImage>>()+size_of::<PngDecodedProperties>()+size_of::<Option<Vec<(String,String)>>>()+size_of::<RasterImage>();
  let result=&mut self.psd.result;let properties=&mut self.properties;let metadata=&mut self.metadata;
  let ready=admit_original_construction_settled(cx,&mut self.construction,&mut self.image,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{
   let source=result.take().unwrap();*properties=Some(PngDecodedProperties{width:source.width,height:source.height,color_type:if header.channels==4{6}else{2},bit_depth:8});*metadata=Some(Vec::new());
   RetainedWorkOutcome{result:Ok((RasterImage{width:source.width,height:source.height,pixels:source.pixels},RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}
  })?;if ready{self.phase=5;}Ok(ready)
 }
 /// 🥞️ Whether the selected image uses the flattened PSD path.
 pub fn flattened_psd(&self)->bool{self.psd.selected()}
 fn step_foreign(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.psd.selected(){return self.finish_psd(cx)}
  if cx.fuel_remaining()==0{return Ok(false)}
  if self.phase==0{self.decode_foreign(cx)}else{self.orient(cx)}
 }
 fn begin_foreign(&mut self,bytes:&mut Option<Vec<u8>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let source=bytes.as_deref();
  if self.psd.selected()||source.is_some_and(|source|source.starts_with(b"8BPS")){return self.psd.step(bytes,&mut self.construction,&mut self.failure,cx)}
  if self.jpeg.is_some()||source.is_some_and(|source|source.starts_with(&[255,216,255])){
   let copy=size_of::<JpegDecodeJob>()+size_of::<JpegDecodeInput>();
   return admit_original_construction_settled(cx,&mut self.construction,&mut self.jpeg,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{
    let data=bytes.take().unwrap();self.orientation=encoded_orientation(&data);
    let result=match JpegDecodeJob::new(JpegDecodeInput{data,max_pixels:MAX_IMAGE_PIXELS,max_bytes:MAXIMUM_ENCODED_BYTES,max_segments:65536,max_working_bytes:536870912}){Ok(job)=>Ok((job,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),Err((error,input))=>{*bytes=Some(input.data);let error=jpeg_error(error);let primary=png_refusal(&error);self.failure=Some(error);Err(primary.with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<JpegDecodeInput>(),..Default::default()}))}};
    RetainedWorkOutcome{result,work:1}
   });
  }
  if self.bmp.is_some()||source.is_some_and(|source|source.starts_with(b"BM")){
   let copy=size_of::<BmpDecodeJob>()+size_of::<DecodeInput>();
   return admit_original_construction_settled(cx,&mut self.construction,&mut self.bmp,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{
    let result=match BmpDecodeJob::new(still_input(bytes.take().unwrap())){Ok(job)=>Ok((job,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),Err((error,input))=>{*bytes=Some(input.data);let error=decode_error(error);let primary=png_refusal(&error);self.failure=Some(error);Err(primary.with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<DecodeInput>(),..Default::default()}))}};
    RetainedWorkOutcome{result,work:1}
   });
  }
  if self.tiff.is_some()||source.is_some_and(|source|source.starts_with(b"II")||source.starts_with(b"MM")){
   let copy=size_of::<TiffDecodeJob>()+size_of::<DecodeInput>();
   return admit_original_construction_settled(cx,&mut self.construction,&mut self.tiff,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{
    let data=bytes.take().unwrap();self.orientation=tiff_orientation(&data).unwrap_or_default();
    let result=match TiffDecodeJob::new(still_input(data)){Ok(job)=>Ok((job,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),Err((error,input))=>{*bytes=Some(input.data);let error=decode_error(error);let primary=png_refusal(&error);self.failure=Some(error);Err(primary.with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<DecodeInput>(),..Default::default()}))}};
    RetainedWorkOutcome{result,work:1}
   });
  }
  if self.webp.is_some()||source.is_some_and(|source|source.starts_with(b"RIFF")){
   if self.webp.is_none(){
    let data=source.ok_or_else(||ValueError::invariant("Raster WebP bytes are absent"))?;
    if !self.webp_orientation_ready{self.scan_webp_orientation(data,cx)?;return Ok(false)}
    if self.webp_source!=Some((data.as_ptr() as usize,data.len())){return Err(ValueError::invariant("Raster WebP source changed before admission").into())}
   }
   let copy=size_of::<WebpDecodeJob>()+size_of::<DecodeInput>();
   return admit_original_construction_settled(cx,&mut self.construction,&mut self.webp,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{
    let data=bytes.take().unwrap();
    let result=match WebpDecodeJob::new(still_input(data)){Ok(job)=>Ok((job,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),Err((error,input))=>{*bytes=Some(input.data);let error=decode_error(error);let primary=png_refusal(&error);self.failure=Some(error);Err(primary.with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<DecodeInput>(),..Default::default()}))}};
    RetainedWorkOutcome{result,work:1}
   });
  }
  let copy=size_of::<GifDecodeJob>()+size_of::<GifDecodeInput>();
  admit_original_construction_settled(cx,&mut self.construction,&mut self.gif,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{
   let result=match GifDecodeJob::new(GifDecodeInput{data:bytes.take().unwrap(),max_pixels:MAX_IMAGE_PIXELS,max_bytes:MAXIMUM_ENCODED_BYTES,max_chunks:65536}){Ok(job)=>Ok((job,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),Err((error,input))=>{*bytes=Some(input.data);let error=gif_error(error);let primary=png_refusal(&error);self.failure=Some(error);Err(primary.with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<GifDecodeInput>(),..Default::default()}))}};
   RetainedWorkOutcome{result,work:1}
  })
 }
 fn decode_foreign(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let still=still_machine(&self.bmp,&self.tiff,&self.webp);
  let done=match(self.jpeg.as_ref(),self.gif.as_ref(),still){(Some(job),_,_)=>job.progress().done,(None,Some(job),_)=>job.progress().done,(None,None,Some(job))=>job.progress().done,(None,None,None)=>false};
  let demand=match(self.jpeg.as_ref(),self.gif.as_ref(),still){
   _ if done=>RetirementDemand{copy_bytes:size_of::<RasterImage>(),depth:1,..Default::default()},
   (Some(job),_,_)=>RetirementDemand{copy_bytes:job.next_copy_byte_demand(),capacity_bytes:job.next_capacity_byte_demand(),depth:job.next_depth_demand(),..Default::default()},
   (None,Some(job),_)=>RetirementDemand{copy_bytes:job.next_copy_byte_demand(),capacity_bytes:job.next_capacity_byte_demand(),depth:job.next_depth_demand(),..Default::default()},
   (None,None,Some(job))=>RetirementDemand{copy_bytes:job.next_copy_byte_demand(),capacity_bytes:job.next_capacity_byte_demand(),depth:job.next_depth_demand(),..Default::default()},
   (None,None,None)=>return Err(ValueError::invariant("Raster image decoder is absent").into()),
  };
  if demand.capacity_bytes>cx.original_turn_ceiling().0.maximum_capacity_bytes{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"Raster image decode allocation exceeds the capacity of any turn").into())}
  let mut grant=cx.retained_grant();
  if grant.maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(false)}
  if done||demand.capacity_bytes!=0{grant.maximum_items=1;}
  if demand.capacity_bytes==0{grant.maximum_capacity_bytes=0;}
  if done{return self.take_foreign(grant,cx)}
  let cancel=cx.borrowed_original_cancel_token()?;let now=cx.clock_source();let deadline=cx.deadline_us();
  let(jpeg,gif,still)=(&mut self.jpeg,&mut self.gif,still_machine_mut(&mut self.bmp,&mut self.tiff,&mut self.webp));
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|match(jpeg,still){
   (Some(job),_)=>job.advance_while(effect,&mut||!cancel.is_cancelled_now()&&now().is_some_and(|instant|instant<deadline)).map(|(_,receipt)|receipt).map_err(|error|(jpeg_error(error),job.last_turn_progress())),
   (None,Some(job))=>job.advance(effect).map(|(_,receipt)|receipt).map_err(|error|(decode_error(error),RetainedCloneProgress::default())),
   (None,None)=>gif.as_mut().unwrap().advance(effect).map(|(_,receipt)|receipt).map_err(|error|(gif_error(error),RetainedCloneProgress::default())),
  })? else{return Ok(false)};
  cx.consume_work(performed);
  match result{Ok(receipt)=>{cx.consume_retained(receipt)?;Ok(false)},Err((error,receipt))=>{cx.consume_retained(receipt)?;Err(self.refuse(error))}}
 }
 fn take_foreign(&mut self,grant:semio_framework_value::RetainedCloneGrant,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let color_type=match still_machine(&self.bmp,&self.tiff,&self.webp){Some(job)=>job.color_type(),None if self.jpeg.is_some()=>2,None=>6};
  let(jpeg,gif,still)=(&mut self.jpeg,&mut self.gif,still_machine_mut(&mut self.bmp,&mut self.tiff,&mut self.webp));
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|match(jpeg,still){
   (Some(job),_)=>job.take_result(effect).map_err(jpeg_error),
   (None,Some(job))=>job.take_result(effect).map_err(decode_error),
   (None,None)=>gif.as_mut().unwrap().take_result(effect).map_err(gif_error),
  })? else{return Ok(false)};
  cx.consume_work(performed);
  let Some((image,receipt))=(match result{Ok(taken)=>taken,Err(error)=>return Err(self.refuse(error))}) else{return Ok(false)};
  cx.consume_retained(receipt)?;
  self.properties=Some(PngDecodedProperties{width:image.width,height:image.height,color_type,bit_depth:8});
  self.metadata=Some(Vec::new());
  if self.orientation==Orientation::NoTransforms{self.image=Some(image);self.phase=5;}else{self.stored=Some(image);self.phase=6;}
  Ok(self.ready())
 }
 fn orient(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.phase==9{
   let copy=size_of::<RasterImage>()+size_of::<Option<RasterImage>>();let stored=&mut self.stored;
   let ready=admit_original_construction_settled(cx,&mut self.construction,&mut self.image,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|RetainedWorkOutcome{result:Ok((stored.take().unwrap(),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1})?;
   if ready{self.phase=5;}return Ok(self.ready())
  }
  let(width,height)=self.stored.as_ref().map(|image|(image.width as usize,image.height as usize)).ok_or_else(||ValueError::invariant("Raster stored image is absent"))?;
  let total=width*height;
  if let Some(pairs)=orientation_pairs(width,height,self.orientation){
   if self.orientation_pair<pairs{
    let count=if self.orientation_pending>0{self.orientation_pending}else{(pairs-self.orientation_pair).min(cx.retained_grant().maximum_copy_bytes/8).min(4096)};if count==0{return Ok(false)}
    let copy=count*8;let(image,pending,at,orientation)=(&mut self.stored,&mut self.orientation_pending,self.orientation_pair,self.orientation);
    let ready=admit_original_construction_settled(cx,&mut self.construction,&mut self.orientation_done,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{orient_pairs(image.as_mut().unwrap(),orientation,at,count);*pending=count;RetainedWorkOutcome{result:Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;
    if ready{self.orientation_pair+=self.orientation_pending;self.orientation_pending=0;self.orientation_done=None;}return Ok(false)
   }
   self.phase=9;return Ok(false)
  }
  if self.phase==6{
   let phase=&mut self.phase;admit_original_construction_settled(cx,&mut self.construction,&mut self.upright,OriginalConstructionDemand{items:1,copy_bytes:size_of::<Vec<u8>>(),capacity_bytes:total*4,release_bytes:0,depth:1},1,|_,_|{let mut pixels=Vec::new();let result=match pixels.try_reserve_exact(total*4){Ok(())=>{*phase=7;let actual=pixels.capacity();Ok((pixels,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Vec<u8>>(),retained_capacity_bytes:actual,..Default::default()}))},Err(_)=>Err(ValueError::invariant("Raster orientation allocation refused"))};RetainedWorkOutcome{result,work:1}})?;return Ok(false)
  }
  let done=self.upright.as_ref().map_or(0,Vec::len)/4;
  if done<total{
   let count=(total-done).min(cx.retained_grant().maximum_copy_bytes/8).min(4096);if count==0{return Ok(false)}
   let copy=count*4;let mut output=None;let(upright,stored,orientation)=(&mut self.upright,&self.stored,self.orientation);
   admit_original_construction_settled(cx,&mut self.construction,&mut output,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{orient_pixels(stored.as_ref().unwrap(),orientation,upright.as_mut().unwrap(),count);RetainedWorkOutcome{result:Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;
   return Ok(false)
  }
  let(out_width,out_height)=oriented_extent(width,height,self.orientation);
  let copy=size_of::<RasterImage>()+size_of::<Option<RasterImage>>();
  let(upright,phase,properties)=(&mut self.upright,&mut self.phase,&mut self.properties);
  admit_original_construction_settled(cx,&mut self.construction,&mut self.image,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{
   if let Some(properties)=properties.as_mut(){properties.width=out_width as u32;properties.height=out_height as u32;}
   *phase=5;
   RetainedWorkOutcome{result:Ok((RasterImage{width:out_width as u32,height:out_height as u32,pixels:upright.take().unwrap()},RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}
  })?;Ok(self.ready())
 }
}

/// 🔎️ Recognizes the still formats decoded beside PNG: JPEG, the first frame of a GIF, BMP, TIFF and WebP.
fn still_image_signature(bytes:&[u8])->bool{bytes.starts_with(b"8BPS")||bytes.starts_with(&[255,216,255])||bytes.starts_with(b"GIF87a")||bytes.starts_with(b"GIF89a")||bytes.starts_with(b"BM")||[&b"II*\0"[..],b"MM\0*",b"II+\0",b"MM\0+"].iter().any(|magic|bytes.starts_with(magic))||bytes.starts_with(b"RIFF")&&bytes.get(8..12)==Some(b"WEBP")}
/// 📦️ The limits every BMP, TIFF and WebP decode stays within.
fn still_input(data:Vec<u8>)->DecodeInput{DecodeInput{data,max_pixels:MAX_IMAGE_PIXELS,max_bytes:MAXIMUM_ENCODED_BYTES}}
/// 🧩️ The running BMP, TIFF or WebP decoder.
fn still_machine<'a>(bmp:&'a Option<BmpDecodeJob>,tiff:&'a Option<TiffDecodeJob>,webp:&'a Option<WebpDecodeJob>)->Option<&'a dyn DecodeMachine>{
 if let Some(job)=bmp{return Some(job)}if let Some(job)=tiff{return Some(job)}if let Some(job)=webp{return Some(job)}None
}
fn still_machine_mut<'a>(bmp:&'a mut Option<BmpDecodeJob>,tiff:&'a mut Option<TiffDecodeJob>,webp:&'a mut Option<WebpDecodeJob>)->Option<&'a mut dyn DecodeMachine>{
 if let Some(job)=bmp{return Some(job)}if let Some(job)=tiff{return Some(job)}if let Some(job)=webp{return Some(job)}None
}
fn decode_error(error:DecodeError)->PngDecodeError{match error{DecodeError::Invalid(message)|DecodeError::Unsupported(message)=>PngDecodeError::Invalid(message),DecodeError::Incomplete=>PngDecodeError::Incomplete,DecodeError::Cancelled=>PngDecodeError::Cancelled,DecodeError::WorkLimit=>PngDecodeError::WorkLimit,DecodeError::AllocationFailed=>PngDecodeError::AllocationFailed}}
fn jpeg_error(error:JpegDecodeError)->PngDecodeError{match error{JpegDecodeError::Invalid(message)|JpegDecodeError::Unsupported(message)=>PngDecodeError::Invalid(message),JpegDecodeError::Incomplete=>PngDecodeError::Incomplete,JpegDecodeError::Cancelled=>PngDecodeError::Cancelled,JpegDecodeError::WorkLimit=>PngDecodeError::WorkLimit}}
fn gif_error(error:GifDecodeError)->PngDecodeError{match error{GifDecodeError::Invalid(message)=>PngDecodeError::Invalid(message),GifDecodeError::Incomplete=>PngDecodeError::Incomplete,GifDecodeError::Cancelled=>PngDecodeError::Cancelled,GifDecodeError::WorkLimit=>PngDecodeError::WorkLimit,GifDecodeError::AllocationFailed=>PngDecodeError::AllocationFailed}}
/// 🔁️ Counts disjoint pixel pairs for orientations that can retain their original allocation.
fn orientation_pairs(width:usize,height:usize,orientation:Orientation)->Option<usize>{match orientation{Orientation::FlipHorizontal=>Some(width/2*height),Orientation::Rotate180=>Some(width*height/2),Orientation::FlipVertical=>Some(width*(height/2)),_=>None}}
/// 🪞️ Swaps a bounded interval of disjoint orientation pairs in the owned image.
fn orient_pairs(image:&mut RasterImage,orientation:Orientation,start:usize,count:usize){
 let(width,height)=(image.width as usize,image.height as usize);
 for pair in start..start+count{let(a,b)=match orientation{
  Orientation::FlipHorizontal=>{let(y,x)=(pair/(width/2),pair%(width/2));(y*width+x,y*width+width-1-x)},
  Orientation::Rotate180=>(pair,width*height-1-pair),
  Orientation::FlipVertical=>{let(y,x)=(pair/width,pair%width);(y*width+x,(height-1-y)*width+x)},
  _=>unreachable!(),
 };for byte in 0..4{image.pixels.swap(a*4+byte,b*4+byte)}}
}
fn oriented_extent(width:usize,height:usize,orientation:Orientation)->(usize,usize){match orientation{Orientation::Rotate90|Orientation::Rotate270|Orientation::Rotate90FlipHorizontal|Orientation::Rotate270FlipHorizontal=>(height,width),_=>(width,height)}}
/// 🔄️ Appends the next `count` upright pixels, the chunked form of the framework's `apply_orientation`.
fn orient_pixels(source:&RasterImage,orientation:Orientation,upright:&mut Vec<u8>,count:usize){
 let(width,height)=(source.width as usize,source.height as usize);let out_width=oriented_extent(width,height,orientation).0;let first=upright.len()/4;
 for index in first..first+count{
  let(x,y)=(index%out_width,index/out_width);
  let(source_x,source_y)=match orientation{Orientation::NoTransforms=>(x,y),Orientation::FlipHorizontal=>(width-1-x,y),Orientation::Rotate180=>(width-1-x,height-1-y),Orientation::FlipVertical=>(x,height-1-y),Orientation::Rotate90=>(y,height-1-x),Orientation::Rotate270=>(width-1-y,x),Orientation::Rotate90FlipHorizontal=>(y,x),Orientation::Rotate270FlipHorizontal=>(width-1-y,out_width-1-x)};
  upright.extend_from_slice(&source.pixels[(source_y*width+source_x)*4..][..4]);
 }
}

use semio_s_artifact_raster_raster_model::{SemioImageFrame,SemioImageMetadataEntry,SemioImageSnapshot,SemioColorspace,STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA,RasterLayerNode,RasterTransform,raster_id_bytes,write_raster_id};

/// 🔡️ A short text held by value, so naming a candidate or carrying a clipboard string never owns heap storage.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct InlineText{bytes:[u8;Self::CAPACITY],len:u8}
impl InlineText{
 /// 📏️ The most UTF-8 bytes one value holds.
 pub const CAPACITY:usize=128;
 /// ✂️ Keeps the longest prefix of whole characters that fits.
 pub fn truncated(text:&str)->Self{let mut len=text.len().min(Self::CAPACITY);while !text.is_char_boundary(len){len-=1}let mut bytes=[0;Self::CAPACITY];bytes[..len].copy_from_slice(&text.as_bytes()[..len]);Self{bytes,len:len as u8}}
 /// 🎯️ The whole text, or nothing when it does not fit.
 pub fn exact(text:&str)->Option<Self>{(text.len()<=Self::CAPACITY).then(||Self::truncated(text))}
 pub fn as_str(&self)->&str{std::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or_default()}
 /// 🔢️ Reads the lower- or upper-case hexadecimal form of the UTF-8 bytes.
 pub fn from_hex(hex:&str)->Option<Self>{
  if hex.len()%2!=0||hex.len()>Self::CAPACITY*2{return None}
  let mut bytes=[0;Self::CAPACITY];
  for(at,pair)in hex.as_bytes().chunks_exact(2).enumerate(){bytes[at]=u8::try_from(char::from(pair[0]).to_digit(16)?*16+char::from(pair[1]).to_digit(16)?).ok()?}
  let len=hex.len()/2;
  std::str::from_utf8(&bytes[..len]).ok()?;
  Some(Self{bytes,len:len as u8})
 }
}

#[derive(Default)]
pub struct RasterCandidateBuilder{pub construction:OriginalConstructionAdmission,pub fitted_from:Option<(u32,u32)>,fit:Option<(semio_framework_pixels_resample::ResizeJob,Vec<u8>)>,pub name:Option<InlineText>,pub transform:RasterTransform,strings:[Option<String>;5],frames:Option<Vec<SemioImageFrame>>,metadata:Option<Vec<SemioImageMetadataEntry>>,row:usize,phase:u8,retirement:RetainedCloneClose}
impl RasterCandidateBuilder{
 pub fn step(&mut self,png:&mut PngIngress,candidate:&mut Option<Candidate>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if candidate.is_some(){return Ok(true)}
  if !png.ready(){return Ok(false)}
  if !self.fit_step(png,cx)?{return Ok(false)}
  if self.phase<5{
   let name=self.name.as_ref().map_or("Imported Image",InlineText::as_str);let index=self.phase as usize;let(prior,tail)=self.strings.split_at_mut(index);let literal=match index{0=>"image-in-asset",1=>"layer",2=>name,3=>prior[0].as_ref().ok_or_else(||ValueError::invariant("Raster asset identity is absent"))?.as_str(),_=>STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};let capacity=if index<2{raster_id_bytes(literal).ok_or_else(||ValueError::invariant("Raster identity extent overflow"))?}else{literal.len()};let copy=size_of::<String>()+capacity;
   let phase=&mut self.phase;admit_original_construction_settled(cx,&mut self.construction,&mut tail[0],OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:capacity,release_bytes:0,depth:1},1,|_,_|{
    let mut value=String::new();let result=match value.try_reserve_exact(capacity){Err(_)=>Err(ValueError::invariant("Raster string allocation refused")),Ok(())=>{if index<2{write_raster_id(literal,&mut value).expect("funded Raster identity output")}else{value.push_str(literal)}let actual=value.capacity();*phase+=1;Ok((value,RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:actual,..Default::default()}))}};RetainedWorkOutcome{result,work:1}
   })?;return Ok(false)
  }
  if self.phase==5{let capacity=size_of::<SemioImageFrame>();let phase=&mut self.phase;admit_original_construction_settled(cx,&mut self.construction,&mut self.frames,OriginalConstructionDemand{items:1,copy_bytes:size_of::<Vec<SemioImageFrame>>(),capacity_bytes:capacity,release_bytes:0,depth:1},1,|_,_|{let mut frames=Vec::new();let result=match frames.try_reserve_exact(1){Ok(())=>{let actual=frames.capacity()*size_of::<SemioImageFrame>();*phase=6;Ok((frames,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Vec<SemioImageFrame>>(),retained_capacity_bytes:actual,..Default::default()}))},Err(_)=>Err(ValueError::invariant("Raster frame allocation refused"))};RetainedWorkOutcome{result,work:1}})?;return Ok(false)}
  if self.phase==6{let count=png.metadata.as_ref().ok_or_else(||ValueError::invariant("Raster text metadata is absent"))?.len();let capacity=count.checked_mul(size_of::<SemioImageMetadataEntry>()).ok_or_else(||ValueError::invariant("Raster metadata extent overflow"))?;let phase=&mut self.phase;admit_original_construction_settled(cx,&mut self.construction,&mut self.metadata,OriginalConstructionDemand{items:1,copy_bytes:size_of::<Vec<SemioImageMetadataEntry>>(),capacity_bytes:capacity,release_bytes:0,depth:1},1,|_,_|{let mut rows=Vec::new();let result=match rows.try_reserve_exact(count){Ok(())=>{let actual=rows.capacity()*size_of::<SemioImageMetadataEntry>();*phase=7;Ok((rows,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Vec<SemioImageMetadataEntry>>(),retained_capacity_bytes:actual,..Default::default()}))},Err(_)=>Err(ValueError::invariant("Raster metadata allocation refused"))};RetainedWorkOutcome{result,work:1}})?;return Ok(false)}
  if self.phase==7{let rows=png.metadata.as_mut().ok_or_else(||ValueError::invariant("Raster metadata owner is absent"))?;if self.row<rows.len(){let copy=size_of::<(String,String)>()+size_of::<SemioImageMetadataEntry>();let mut output=None;admit_original_construction_settled(cx,&mut self.construction,&mut output,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let(key,value)=std::mem::take(&mut rows[self.row]);self.metadata.as_mut().unwrap().push(SemioImageMetadataEntry{key,value});self.row+=1;RetainedWorkOutcome{result:Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;return Ok(false)}let mut output=None;let copy=size_of::<u8>();admit_original_construction_settled(cx,&mut self.construction,&mut output,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{self.phase=8;RetainedWorkOutcome{result:Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;return Ok(false)}
  let properties=png.properties.ok_or_else(||ValueError::invariant("Raster PNG properties are absent"))?;let colorspace=match properties.color_type{0=>SemioColorspace::Grayscale,2=>SemioColorspace::Rgb,3=>SemioColorspace::Indexed,4=>SemioColorspace::GrayscaleAlpha,6=>SemioColorspace::Rgba,_=>return Err(ValueError::invariant("Raster PNG colorspace is invalid").into())};if png.image.is_none(){return Err(ValueError::invariant("Raster decoded image is absent").into())}
  let copy=size_of::<Candidate>()+size_of::<SemioImageSnapshot>()+size_of::<SemioImageFrame>()+size_of::<RasterImage>();
  admit_original_construction_settled(cx,&mut self.construction,candidate,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{
   let image=png.image.take().unwrap();let mut frames=self.frames.take().unwrap();frames.push(SemioImageFrame{delay_ms:0,rgba8:image.pixels});let mut take=|index:usize|self.strings[index].take().unwrap();let asset=take(0);let id=take(1);let name=take(2);let key=take(3);let schema=take(4);let snapshot=SemioImageSnapshot{schema,width:properties.width,height:properties.height,colorspace,bit_depth:8,frames,icc:None,metadata:self.metadata.take().unwrap()};let layer=RasterLayerNode::Pixel{id,name,visible:true,locked:false,clipping:false, alpha_locked: false,opacity:1.0,blend_mode:Default::default(),transform:std::mem::take(&mut self.transform),mask:None,width:Some(properties.width),height:Some(properties.height),image_key:Some(key), content: None, style: None};
   RetainedWorkOutcome{result:Ok(((asset,Some(snapshot),layer),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}
  })
 }
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.retirement.is_empty(){return self.retirement.demands(body)}for value in &self.strings{if value.is_some(){return self.retirement.next_owner_demands::<String>(true,&None,body)}}if self.frames.is_some(){return self.retirement.next_owner_demands::<Vec<SemioImageFrame>>(true,&None,body)}if self.metadata.is_some(){return self.retirement.next_owner_demands::<Vec<SemioImageMetadataEntry>>(true,&None,body)}Ok(Default::default())}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  self.fit=None;
  if !self.retirement.is_empty(){return self.retirement.step_granted(body,effect)}
  let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
   for value in &mut self.strings{if value.is_some(){return Ok(self.retirement.begin_granted(value,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}}
   macro_rules! retire{($field:ident)=>{if self.$field.is_some(){return Ok(self.retirement.begin_granted(&mut self.$field,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}};}
   retire!(frames);retire!(metadata);Ok(RetainedCloneStep::Complete(Default::default()))
  })();
  RetirementPollExit::settle(effect,result)
 }
 /// 🔬️ Scales a decoded image above the import extent, a bounded piece per turn; `true` once it fits.
 fn fit_step(&mut self,png:&mut PngIngress,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  use semio_framework_pixels_resample::{Filter,Rect,ResizeJob};
  let refused=|_|ValueError::literal(ValueRefusalKind::InvalidValue,"raster.image.too-large");
  let Some(image)=png.image.as_mut() else{return Ok(true)};
  let to=image_storage::fitted_extent(image.width,image.height);
  if to==(image.width,image.height){return Ok(true)}
  if cx.fuel_remaining()==0{return Ok(false)}
  if self.fit.is_none(){
   let job=ResizeJob::new((image.width,image.height),to,Filter::Bicubic,Rect{x:0,y:0,width:to.0,height:to.1}).map_err(refused)?;
   let length=to.0 as usize*to.1 as usize*4;let mut output=Vec::new();output.try_reserve_exact(length).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"raster.image.too-large"))?;output.resize(length,0);
   self.fit=Some((job,output));return Ok(false)
  }
  let units=cx.fuel_remaining().min(16_384);
  let Some((job,output))=self.fit.as_mut() else{return Ok(false)};
  let progress=job.step(&image.pixels,output,units as usize).map_err(refused)?;
  cx.consume_work(u128::from(units));
  if progress.done{
   let Some((_,output))=self.fit.take() else{return Ok(false)};
   self.fitted_from=Some((image.width,image.height));(image.width,image.height,image.pixels)=(to.0,to.1,output);
   if let Some(properties)=png.properties.as_mut(){(properties.width,properties.height)=to;}
  }
  Ok(false)
 }
 pub fn empty(&self)->bool{self.fit.is_none()&&self.strings.iter().all(Option::is_none)&&self.frames.is_none()&&self.metadata.is_none()&&self.retirement.is_empty()}
}

#[cfg(test)]
mod pixel_limit_tests{
 use super::*;
 #[test]
 fn every_decoder_names_the_pixel_limit_in_english_and_german(){
  let law:serde_json::Value=serde_json::from_str(include_str!("🧪️pixel-limit/fixture.json")).unwrap();
  assert_eq!(law["maximumPixels"].as_u64(),Some(MAX_IMAGE_PIXELS as u64));
  assert_eq!(law["maximumEncodedBytes"].as_u64(),Some(MAXIMUM_ENCODED_BYTES as u64));
  let told=format!("{} | {}",law["en"].as_str().unwrap(),law["de"].as_str().unwrap());
  assert_eq!(PIXEL_LIMIT_REFUSAL,told);
  for message in ["PNG pixel limit exceeded","JPEG pixel limit exceeded","GIF dimensions exceed limit","BMP pixel limit exceeded","TIFF pixel limit exceeded","WebP pixel limit exceeded"]{assert_eq!(decoder_refusal_text(message),told);}
  assert_eq!(decoder_refusal_text("Invalid PNG header"),"Invalid PNG header");
  for case in law["cases"].as_array().unwrap(){
   assert_eq!(case["width"].as_u64().unwrap()*case["height"].as_u64().unwrap()>MAX_IMAGE_PIXELS as u64,case["refused"].as_bool().unwrap());
  }
 }
}
