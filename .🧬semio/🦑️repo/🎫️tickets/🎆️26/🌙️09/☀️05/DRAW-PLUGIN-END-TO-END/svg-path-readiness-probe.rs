pub static SVG_PATH_READY_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub enum PathCommand { MoveTo { x:f64, y:f64 } }
#[derive(semio_framework_value::RetireOwned)]
pub struct SvgPathProbeFields { x:f64, y:f64 }
impl semio_framework_value::retirement::RetireOwned for PathCommand {
    type RetirementCursor = <SvgPathProbeFields as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self) -> bool { SVG_PATH_READY_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed); true }
    fn retirement_seed(self) -> Self::RetirementCursor { match self { Self::MoveTo { x, y } => semio_framework_value::retirement::RetireOwned::retirement_seed(SvgPathProbeFields { x, y }) } }
    fn controlled_retirement_supported() -> bool { <SvgPathProbeFields as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path: &semio_framework_value::retirement::RetirementSupport<'_>) -> bool { path.supports::<SvgPathProbeFields>() }
}
