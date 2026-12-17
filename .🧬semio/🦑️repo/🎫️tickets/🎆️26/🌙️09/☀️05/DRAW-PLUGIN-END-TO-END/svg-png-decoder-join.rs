//! 🔗️ Pays the source-bound SVG image split before admitting its PNG decoder.
use semio_framework_pixels::png_decoding::{PngDecodeJob,PngDecodeLimits};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,ValueError,ValueRefusalKind,paged::PagedBytes,retirement::controlled::ControlledRetirement};
use super::image::{BoundSvgImage,SvgImageMetadata};
pub fn advance<const N:usize>(image:&mut BoundSvgImage<N>,png:&mut Option<ControlledRetirement<PagedBytes<N>>>,metadata:&mut Option<SvgImageMetadata>,decoder:&mut Option<PngDecodeJob<PagedBytes<N>>>,limits:PngDecodeLimits,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(bool,RetainedCloneProgress),ValueError>{
 if !image.matches_source(effect){return RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"SVG PNG decoder changed source")),work:0}}
 if decoder.is_some(){return RetainedWorkOutcome{result:Ok((true,Default::default())),work:0}}
 if png.is_none(){let turn=image.split(png,metadata,effect);return RetainedWorkOutcome{result:turn.result.map(|receipt|(false,receipt)),work:turn.work}}
 if metadata.is_none(){return RetainedWorkOutcome{result:Err(ValueError::invariant("SVG PNG metadata absent")),work:0}}
 let turn=super::decode::admit(png.as_mut().unwrap(),decoder,limits,effect);RetainedWorkOutcome{result:turn.result.map(|receipt|(decoder.is_some(),receipt)),work:turn.work}
}
