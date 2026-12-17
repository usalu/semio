//! ♻️ Paid decoder control offered to prepared retirement work.
use semio_framework_value_control_physical::ValueError;

pub trait NativePreparedDecodeControl {
    fn available_work_units(&mut self) -> Result<u64, ValueError>;
    fn checkpoint(&mut self) -> Result<(), ValueError>;
    fn admit_turn_capacity(&mut self, bytes: usize) -> Result<(), ValueError>;
    fn charge(&mut self, bytes: usize) -> Result<(), ValueError>;
}
