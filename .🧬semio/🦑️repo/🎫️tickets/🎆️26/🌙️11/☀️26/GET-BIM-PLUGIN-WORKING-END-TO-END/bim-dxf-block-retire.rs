
/// 🧱️ One original block path, retaining its raw layer and style.
#[derive(Debug, PartialEq)]
pub struct BlockPath(pub Option<u32>, pub u32, pub bool, pub bool, pub Vec<[f64; 2]>);

/// ♻️ Controlled retirement state for a block path.
#[doc(hidden)]
#[derive(semio_framework_value::RetireOwned)]
pub struct RetiringBlockPath { layer: Option<u32>, style: u32, closed: bool, text: bool, points: ReadyPoints }
impl semio_framework_value::retirement::RetireOwned for BlockPath {
    type RetirementCursor = <RetiringBlockPath as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor {
        semio_framework_value::retirement::RetireOwned::retirement_seed(RetiringBlockPath { layer: self.0, style: self.1, closed: self.2, text: self.3, points: ReadyPoints(self.4) })
    }
    fn retirement_ready(&self) -> bool { true }
    fn retirement_always_ready() -> bool { true }
    fn controlled_retirement_supported() -> bool { <RetiringBlockPath as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
}
