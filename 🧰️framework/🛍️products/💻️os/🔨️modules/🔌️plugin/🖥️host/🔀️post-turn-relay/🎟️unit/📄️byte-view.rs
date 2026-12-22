//! 📄️ Bounded immutable slices borrowed under the native job input Source.

const MAXIMUM_SLICES: usize = 8;

#[derive(Clone, Copy)]
enum ByteBacking<'a> {
    Slice(&'a [u8]),
    Slices(&'a [&'a [u8]]),
}

/// 📎️ One exact input extent backed by caller-owned immutable bytes.
#[derive(Clone, Copy)]
pub struct GuestRelayBytes<'a> {
    backing: ByteBacking<'a>,
    length: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum GuestRelayByteIdentity {
    Slice { address: usize, length: usize },
    Slices { address: usize, count: usize, length: usize },
}

impl<'a> GuestRelayBytes<'a> {
    /// 📑️ Borrows a single contiguous input.
    pub fn from_slice(bytes: &'a [u8]) -> Self {
        Self { backing: ByteBacking::Slice(bytes), length: bytes.len() }
    }

    /// 🧱️ Borrows an ordered input whose backing and slice list stay immutable through the call.
    pub fn from_slices(slices: &'a [&'a [u8]]) -> Option<Self> {
        if slices.len() > MAXIMUM_SLICES { return None; }
        let length = slices.iter().try_fold(0usize, |total, slice| total.checked_add(slice.len()))?;
        Some(Self { backing: ByteBacking::Slices(slices), length })
    }

    pub(super) fn segments<R>(self, receive: impl FnOnce(&[&[u8]]) -> R) -> R {
        match self.backing { ByteBacking::Slice(bytes) => receive(&[bytes]), ByteBacking::Slices(slices) => receive(slices) }
    }

    pub(super) fn len(self) -> usize { self.length }

    pub(super) fn identity(self) -> GuestRelayByteIdentity {
        match self.backing {
            ByteBacking::Slice(bytes) => GuestRelayByteIdentity::Slice { address: bytes.as_ptr() as usize, length: self.length },
            ByteBacking::Slices(bytes) => GuestRelayByteIdentity::Slices { address: bytes.as_ptr() as usize, count: bytes.len(), length: self.length },
        }
    }

    /// 📏️ Lends the remainder of the single physical slice that contains this logical offset.
    pub(super) fn tail(self, mut offset: usize) -> Option<&'a [u8]> {
        match self.backing {
            ByteBacking::Slice(bytes) => bytes.get(offset..),
            ByteBacking::Slices(slices) => {
                for slice in slices {
                    if offset < slice.len() { return slice.get(offset..); }
                    offset -= slice.len();
                }
                (offset == 0).then_some(&[])
            }
        }
    }
}
