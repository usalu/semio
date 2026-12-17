//! 🧭 Execute an already validated canvas scope plan into one disposable candidate.

/// 🧱 A candidate owns all effects until `publish` succeeds.
pub trait CanvasCandidate {
    type Mark;
    type Error;
    fn begin(&mut self, scope: &CanvasScope, serial: u64) -> Result<Self::Mark, Self::Error>;
    fn paint(&mut self, index: usize, isolated_node: bool) -> Result<(), Self::Error>;
    fn end(&mut self, mark: Self::Mark) -> Result<(), Self::Error>;
    fn finish(&mut self) -> Result<(), Self::Error>;
    fn publish(self) -> Result<(), Self::Error>;
}

/// ❌ The candidate or a malformed scope plan was rejected.
#[derive(Debug, PartialEq, Eq)]
pub enum CanvasExecuteError<E> { Candidate(E), InvalidPlan, Allocation, Capacity }

/// 🎨 Paints in plan order and publishes only a balanced, finished candidate.
pub fn execute_canvas_candidate<C: CanvasCandidate>(mut candidate: C, ops: &[CanvasScopeOp], depth_limit: usize) -> Result<(), CanvasExecuteError<C::Error>> {
    let mut stack: Vec<(&CanvasScopeIdentity, C::Mark)> = Vec::new();
    stack.try_reserve_exact(depth_limit).map_err(|_| CanvasExecuteError::Allocation)?;
    let mut serial = 0u64;
    for op in ops {
        match op {
            CanvasScopeOp::Begin(scope) => {
                if stack.len() >= depth_limit { return Err(CanvasExecuteError::InvalidPlan); }
                serial = serial.checked_add(1).ok_or(CanvasExecuteError::Capacity)?;
                let mark = candidate.begin(scope, serial).map_err(CanvasExecuteError::Candidate)?;
                stack.push((&scope.identity, mark));
            }
            CanvasScopeOp::Paint(index) => {
                let isolated_node = matches!(stack.last(), Some((CanvasScopeIdentity::Layer(i), _)) if i == index);
                candidate.paint(*index, isolated_node).map_err(CanvasExecuteError::Candidate)?;
            }
            CanvasScopeOp::End(identity) => {
                if stack.last().is_none_or(|(open, _)| *open != identity) { return Err(CanvasExecuteError::InvalidPlan); }
                let (_, mark) = stack.pop().ok_or(CanvasExecuteError::InvalidPlan)?;
                candidate.end(mark).map_err(CanvasExecuteError::Candidate)?;
            }
        }
    }
    if !stack.is_empty() { return Err(CanvasExecuteError::InvalidPlan); }
    candidate.finish().map_err(CanvasExecuteError::Candidate)?;
    candidate.publish().map_err(CanvasExecuteError::Candidate)
}
