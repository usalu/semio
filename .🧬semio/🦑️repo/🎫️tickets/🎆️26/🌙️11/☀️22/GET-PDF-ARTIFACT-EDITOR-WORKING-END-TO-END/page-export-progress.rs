#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageExportProgress {
    pub phase: u8,
    pub completed_pages: u32,
    pub total_pages: u32,
}

impl PageExportProgress {
    pub const WIDTH: usize = 16;

    pub fn to_wire(self) -> Option<[u8; Self::WIDTH]> {
        self.valid().then(|| {
            let mut out = [0; Self::WIDTH];
            out[..4].copy_from_slice(b"SPG1");
            out[4] = self.phase;
            out[8..12].copy_from_slice(&self.completed_pages.to_le_bytes());
            out[12..].copy_from_slice(&self.total_pages.to_le_bytes());
            out
        })
    }

    pub fn from_wire(bytes: &[u8]) -> Option<Self> {
        let bytes: &[u8; Self::WIDTH] = bytes.try_into().ok()?;
        if bytes[..4] != *b"SPG1" || bytes[5..8] != [0, 0, 0] { return None; }
        let value = Self {
            phase: bytes[4],
            completed_pages: u32::from_le_bytes(bytes[8..12].try_into().ok()?),
            total_pages: u32::from_le_bytes(bytes[12..].try_into().ok()?),
        };
        value.valid().then_some(value)
    }

    fn valid(self) -> bool {
        self.total_pages > 0 && match self.phase {
            0 => self.completed_pages == 0,
            1 | 2 | 4 => self.completed_pages < self.total_pages,
            3 => self.completed_pages == self.total_pages,
            _ => false,
        }
    }

    fn rank(self) -> u8 {
        match self.phase { 0 => 0, 4 => 1, 1 => 2, 2 => 3, 3 => 4, _ => u8::MAX }
    }

    pub fn advances(self, previous: Option<Self>) -> bool {
        self.valid() && previous.is_none_or(|previous| {
            self.total_pages == previous.total_pages
                && (self.completed_pages, self.rank()) > (previous.completed_pages, previous.rank())
        })
    }
}
