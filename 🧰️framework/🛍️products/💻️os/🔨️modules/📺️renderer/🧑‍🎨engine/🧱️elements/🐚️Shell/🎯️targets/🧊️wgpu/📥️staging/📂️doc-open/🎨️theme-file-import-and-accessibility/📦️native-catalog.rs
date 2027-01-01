use semio_renderer_wgpu_shell_surfaces::{NativeCatalogDocument, NativePickedCatalog};

/// 📦️ The private picker source remains held until its exact operation and backbone drain settle.
#[derive(Clone, Debug)]
pub struct NativeCatalogTransfer {
    pub picked: NativePickedCatalog,
    operation: Option<(u64, u64)>,
    pub forwarded: bool,
    drained: bool,
    terminal: Option<bool>,
    pub settled: bool,
}

impl NativeCatalogTransfer {
    pub fn new(picked: NativePickedCatalog) -> Self {
        Self { picked, operation: None, forwarded: false, drained: false, terminal: None, settled: false }
    }

    /// 🪪️ A document ID alone does not identify a live native destination.
    pub fn owns_document(&self, document: &NativeCatalogDocument) -> bool {
        &self.picked.destination == document
    }

    /// 🔗️ Captures the exact original admission receipt for the last chunk of this file.
    pub fn bind_operation(&mut self, operation: u64, generation: u64) -> bool {
        *self.operation.get_or_insert((operation, generation)) == (operation, generation)
    }

    pub fn is_operation(&self, operation: u64) -> bool {
        self.operation.is_some_and(|(id, _)| id == operation)
    }

    pub fn owns_operation(&self, operation: u64, generation: u64) -> bool {
        self.operation == Some((operation, generation))
    }

    /// ⏳️ An admitted native file keeps its source through the operation's drain, even when the picker is superseded.
    pub fn requires_settlement(&self) -> bool { self.operation.is_some() && !self.settled }

    pub fn accepts_message(&self) -> bool { self.operation.is_some() && !self.drained && !self.settled }

    pub fn drain(&mut self) { self.drained = true; }

    pub fn note_terminal(&mut self, succeeded: bool) { self.terminal.get_or_insert(succeeded); }

    /// 📨️ A terminal result can overtake host effects; both exact receipts are needed.
    pub fn ready_outcome(&self) -> Option<(u64, u64, bool)> {
        if self.settled || !self.drained { return None; }
        let (operation, generation) = self.operation?;
        Some((operation, generation, self.terminal?))
    }
}
