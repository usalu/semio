#[derive(Clone, Copy, PartialEq, Eq)]
struct InspectorPage<'a> {
    instance: u32,
    document: &'a str,
    revision: [u8; 32],
    artifact_generation: u64,
    page: u32,
    epoch: u64,
}

impl InspectorPage<'_> {
    fn navigate(&mut self, page: u32) {
        if self.page != page {
            self.epoch = self.epoch.saturating_add(1);
            self.page = page;
        }
    }

    fn accepts(&self, rendered: Option<Self>) -> bool {
        self.epoch != u64::MAX && rendered == Some(*self)
    }
}
