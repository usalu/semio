//! 🧪️ Controlled tessellation retirement preserves its owner until empty.

use super::preview_retirement::TessellationRetirement;
use semio_framework_3d_brep_tessellation::TessellationJob;

#[test]
fn cold_tessellator_retires_incrementally_or_abandons_safely() {
    let mut retirement = TessellationRetirement::new(TessellationJob::new(0.01).detach_retirement());
    assert!((0..10_000).any(|_| retirement.step().unwrap().0));
    drop(retirement);
    drop(TessellationRetirement::new(TessellationJob::new(0.01).detach_retirement()));
}
