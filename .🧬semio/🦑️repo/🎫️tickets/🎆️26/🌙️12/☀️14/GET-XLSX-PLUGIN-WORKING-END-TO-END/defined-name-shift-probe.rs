extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;
pub const XLSX_MAX_COLUMN:u32=16_383; pub const XLSX_MAX_ROW:u32=1_048_576;
pub fn column_index(s:&str)->Option<u32> { let mut n=0u32; for c in s.bytes() { if !c.is_ascii_alphabetic(){return None} n=n.checked_mul(26)?.checked_add(u32::from(c.to_ascii_uppercase()-b'A'+1))?; } n.checked_sub(1) }
pub fn column_letter(mut n:u32)->String { n+=1; let mut s=String::new(); while n>0 { n-=1; s.insert(0,(b'A'+(n%26) as u8) as char); n/=26; } s }
#[path="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/📋️shared-formula/🦀️.rs"] mod shared;
#[test] fn protects_out_of_grid_names_but_moves_real_cells() { assert_eq!(shared::translate_formula("XFE1+A1048577+A1",1,1),"XFE1+A1048577+B2"); }
#[test] fn valid_cells_that_move_off_grid_are_ref_errors() { assert_eq!(shared::translate_formula("XFD1048576+A1",1,1),"#REF!+B2"); }
