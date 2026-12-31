
/// ♻️ Controlled retirement state for a projected path.
#[doc(hidden)]
#[derive(semio_framework_value::RetireOwned)]
pub struct RetiringVectorStroke {
    points: underlays::ReadyPoints,
    closed: bool,
    colour: Option<[f64; 3]>,
    dashed: bool,
}
impl semio_framework_value::retirement::RetireOwned for VectorStroke {
    type RetirementCursor = <RetiringVectorStroke as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor {
        semio_framework_value::retirement::RetireOwned::retirement_seed(RetiringVectorStroke { points: underlays::ReadyPoints(self.points), closed: self.closed, colour: self.colour, dashed: self.dashed })
    }
    fn retirement_ready(&self) -> bool { true }
    fn retirement_always_ready() -> bool { true }
    fn controlled_retirement_supported() -> bool { <RetiringVectorStroke as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
}
