//! 🔢️ Bounded volume selection for the spatial placement portfolio.

use crate::load::Context;
use crate::rules::Body;
use semio_s_plugin_nest_foundation::InstanceId;

pub(crate) fn epsilon(limit: f64) -> f64 { limit * (16.0 * f64::EPSILON) }

pub(crate) fn exceeds_limit(volume: f64, limit: f64) -> bool { volume - limit > epsilon(limit) }

pub(crate) fn prioritize(context: &Context, present: &[Body], queue: &mut [InstanceId]) {
    semio_s_plugin_nest_subset_priority::prioritize_sync(context.model.problem.rules.volume_limit(), present.iter().map(|body| body.solid.volume), queue, |id| context.model.orientations[id.part as usize][0].volume);
}
