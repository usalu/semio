//! 🧬️ Canonical action compare traversal over actual fields.
use crate::*;
use semio_ui_contract_values_compare::{ui_compare_fields,ui_compare_scalar};
use semio_ui_contract_values_compare::*;
ui_compare_scalar!(Trigger);
crate::ui_action_field_catalog!(ui_compare_fields);
