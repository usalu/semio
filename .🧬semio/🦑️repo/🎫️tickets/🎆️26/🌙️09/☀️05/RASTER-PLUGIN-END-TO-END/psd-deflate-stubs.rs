// 🧪️ ZIP boundary stand-ins for a standalone harness using the real PSD PackBits implementation.
extern crate self as semio_framework_deflate;
extern crate self as semio_framework_value;

pub struct ValueError;
pub enum ValueRefusalKind {
    Canceled,
}
impl ValueError {
    pub fn literal(_: ValueRefusalKind, _: &'static str) -> Self {
        Self
    }
}

pub struct DeflateEncodeProgress;
pub trait DeflateEncodeControl {
    fn admit(&mut self, bytes: usize) -> Result<(), ValueError>;
    fn checkpoint(&mut self, progress: DeflateEncodeProgress) -> Result<(), ValueError>;
}
pub fn deflate_controlled(_: &[u8], _: &mut dyn DeflateEncodeControl) -> Result<Vec<u8>, ValueError> {
    panic!("this harness does not exercise DEFLATE")
}

pub struct Inflater;
impl Inflater {
    pub fn new() -> Self {
        panic!("this harness does not exercise DEFLATE")
    }
    pub fn advance(&mut self, _: &mut Option<u8>, _: bool) -> Result<InflateOutcome, ValueError> {
        panic!("this harness does not exercise DEFLATE")
    }
}
pub enum InflateOutcome {
    NeedInput,
    Wrote(u8),
    Done,
}

pub mod checksum {
    pub fn adler32_update(_: u32, _: &[u8]) -> u32 {
        panic!("this harness does not exercise DEFLATE")
    }
}
