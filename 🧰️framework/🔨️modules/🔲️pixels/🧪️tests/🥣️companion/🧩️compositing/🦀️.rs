//! 🧩️ The compositing laws.
pub use semio_framework_pixels::compositing::*;
use crate::retirement::RasterLease;
use crate::RasterImage;
use crate::editing::PixelEditError;
use std::sync::Arc;

#[path = "../../../🧩️compositing/🧪️tests/🦀️.rs"]
pub(crate) mod tests;
use semio_framework_pixels::compositing::effect::{CompositeEffect,CompositeShadow,EffectFilterJob};

#[path = "../../../🧩️compositing/✨️effect/🧪️tests/🦀️.rs"]
mod effect_laws;
