//! 🔲️ Pixel source, compute, result and publication work for Raster document owners.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::{RasterAssetChild, RasterLayerNode, RasterOwnedMap, RasterOwnedMapInsert};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
pub use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::PreviewSeed as RasterPreviewSeed;
use semio_s_artifact_raster_raster_host_retirement_bounds::retirement::*;
use semio_s_artifact_raster_raster_host_retirement_bounds::bounds_census::*;
use semio_s_artifact_raster_raster_host_retirement_bounds::snapshot_clone::{empty_vec, raster_exact_string_from_parts};
use semio_s_artifact_raster_raster_host_retirement_bounds::RASTER_MAXIMUM_NESTED_DEPTH;
use semio_s_artifact_raster_raster_model::RASTER_OWNED_FIELD_BYTES;

#[path = "../🔲️pixel-source/🦀️.rs"]
mod pixel_source;
pub use pixel_source::*;

#[path = "../🖼️image-copy/🦀️.rs"]
mod image_copy;
pub use image_copy::*;

#[path = "../🔲️pixel-compute/🦀️.rs"]
mod pixel_compute;
pub use pixel_compute::*;

#[path = "../🔲️pixel-result/🦀️.rs"]
mod pixel_result;
pub use pixel_result::*;

#[path = "../🔲️pixel-publication/🦀️.rs"]
mod pixel_publication;
pub use pixel_publication::*;

#[path = "../🖼️asset-publication/🦀️.rs"]
mod asset_publication;
pub use asset_publication::*;
