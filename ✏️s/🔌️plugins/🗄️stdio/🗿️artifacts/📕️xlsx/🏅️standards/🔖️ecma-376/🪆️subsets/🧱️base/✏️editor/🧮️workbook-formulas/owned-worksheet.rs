//! 📄 Original-bound custody of the real worksheet target.
use super::sheet_target::WorksheetTarget;
super::scope_owner::define_scope!(OwnedWorksheet<'a, 'b>, WorksheetTarget<'a, 'b>);
