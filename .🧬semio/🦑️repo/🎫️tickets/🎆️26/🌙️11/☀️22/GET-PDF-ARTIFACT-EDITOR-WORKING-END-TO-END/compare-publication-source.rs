//! 🪪️ The original Compare source and the committed source allowed to show its result.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompareSource<'a> {
    pub instance: u32,
    pub document: &'a str,
    pub revision: [u8; 32],
}

impl CompareSource<'_> {
    /// 🔒️ Admits a report only to the same committed document and full canonical revision.
    pub fn admits(self, live: Option<CompareSource<'_>>) -> bool {
        !self.document.is_empty() && live.is_some_and(|live| {
            self.instance == live.instance && self.document == live.document && self.revision == live.revision
        })
    }
}
