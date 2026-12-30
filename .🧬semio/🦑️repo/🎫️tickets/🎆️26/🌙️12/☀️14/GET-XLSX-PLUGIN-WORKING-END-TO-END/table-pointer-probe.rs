extern crate self as ui_contract;
pub const TABLE_COLUMN_WIDTH_PX: f32 = 192.0;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/table-band.rs"]
mod table_band;
pub use table_band::TableBandAxis;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/table-pointer.rs"]
mod table_pointer;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/table-pointer-test.rs"]
mod tests;
