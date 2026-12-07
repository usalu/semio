//! 🎯️ Owns a transport together with the real window focus lease for its entire transfer.
use super::adapter::{Adapter, AdapterFailure, Atoms, Budget, FocusLease, Progress, Transport};
use super::focus::{X11FocusLease, X11FocusReader};
use super::RequestId;

/// 🔒️ A transfer whose authority cannot be replaced by its worker caller.
pub struct FocusedAdapter<T: Transport> {
    adapter: Adapter<T>,
    reader: X11FocusReader,
    lease: X11FocusLease,
}

impl<T: Transport> FocusedAdapter<T> {
    /// 🌱️ Binds the transport to the current acquisition of the exact owning window.
    fn new(transport: T, id: RequestId, reader: X11FocusReader, atoms: Atoms, deadline: u64, limit: usize) -> Result<Self, T> {
        let Some(lease) = reader.lease() else { return Err(transport) };
        let focus = FocusLease { surface: u64::from(lease.window()), generation: lease.generation() };
        Ok(Self { adapter: Adapter::new(transport, id, focus, atoms, deadline, limit), reader, lease })
    }
    /// ⏩️ Revalidates focus before and after each bounded platform or copy operation.
    pub fn advance(&mut self, id: RequestId, now: u64, cancelled: bool, out: &mut [u8], budget: &mut Budget) -> Result<Progress, AdapterFailure> {
        let focus = self.reader.matches(self.lease).then_some(FocusLease { surface: u64::from(self.lease.window()), generation: self.lease.generation() });
        let result = self.adapter.advance(id, focus, now, cancelled, out, budget);
        if !self.reader.matches(self.lease) { return Err(AdapterFailure::StaleFocus); }
        result
    }
    /// 🧹️ Retires the transport even after its window loses focus.
    pub fn close(&mut self, id: RequestId, budget: &mut Budget) -> Result<bool, AdapterFailure> { self.adapter.close(id, budget) }
}

#[cfg(unix)]
impl FocusedAdapter<super::wire::X11Transport> {
    /// 🔌️ Rejects mismatched requestor and selection atoms before adopting the connection.
    pub fn new_x11(transport: super::wire::X11Transport, id: RequestId, reader: X11FocusReader, atoms: Atoms, deadline: u64, limit: usize) -> Result<Self, super::wire::X11Transport> {
        if !transport.matches_atoms(atoms) { return Err(transport); }
        Self::new(transport, id, reader, atoms, deadline, limit)
    }
}

#[cfg(test)]
use super::focus::X11FocusOwner;
#[cfg(test)]
#[path = "🧪️tests/🎯️focused.rs"]
mod tests;
