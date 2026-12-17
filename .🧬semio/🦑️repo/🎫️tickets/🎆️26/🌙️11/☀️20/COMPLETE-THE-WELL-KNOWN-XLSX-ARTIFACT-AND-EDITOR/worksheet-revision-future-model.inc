extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_mutations;
pub mod standards {
    pub mod v_ecma_376 {
        pub mod subsets {
            pub mod base {
                pub mod schema {
                    pub mod snapshot { pub use crate::XlsxSnapshot; }
                    pub mod vocabulary { pub mod revision { pub use crate::RevisionPollTurn; } }
                    pub mod mutations { pub mod cell_address { pub use crate::WorksheetAddressCursor; } }
                }
            }
        }
    }
}

pub struct OriginalWorksheetRead { owner: Arc<XlsxSnapshot>, binding: OriginalSourceBinding }
impl OriginalWorksheetRead {
    fn snapshot(&self) -> &XlsxSnapshot { &self.owner }
    fn lease(&self) -> Option<(usize, u16, u64)> { Some((17, 29, 61)) }
    fn matches_turn(&self, cx: &StepContext<'_>) -> bool { self.binding.matches(cx) }
    fn matches(&self, _: u64, _: [u8; 32], owner: &Arc<XlsxSnapshot>) -> bool { Arc::ptr_eq(&self.owner, owner) }
    fn current(&self) -> bool { true }
}

#[derive(Default)]
pub struct RevisionPollTurn { funded: bool }

pub struct WorksheetAddressCursor { completed: bool }
impl WorksheetAddressCursor {
    async fn into_retained_revision<S: Send + Sync>(
        mut self: Box<Self>, source: S, project: impl for<'a> Fn(&'a S) -> &'a XlsxSnapshot + Send + Sync,
        turns: &std::sync::Mutex<RevisionPollTurn>, current: impl Fn(&S) -> bool + Send + Sync,
    ) -> (Box<Self>, S, Result<(), &'static str>) {
        use std::{future::poll_fn, task::Poll};
        let fixed = std::ptr::from_ref(project(&source)) as usize;
        let result = poll_fn(|_| {
            let mut turn = turns.lock().unwrap();
            if !std::mem::take(&mut turn.funded) { return Poll::Pending; }
            if !current(&source) || fixed != std::ptr::from_ref(project(&source)) as usize {
                return Poll::Ready(Err("cancelled"));
            }
            if self.completed { Poll::Ready(Ok(())) }
            else { self.completed = true; Poll::Pending }
        }).await;
        (self, source, result)
    }
}

mod revision {
    use super::{OriginalWorksheetRead, XlsxSnapshot, RevisionPollTurn, WorksheetAddressCursor, StepContext};
    use std::{future::Future, pin::Pin, sync::{Arc, Mutex}};
    include!("common.rs");
}
#[path = "future-birth.rs"]
mod future_birth;
