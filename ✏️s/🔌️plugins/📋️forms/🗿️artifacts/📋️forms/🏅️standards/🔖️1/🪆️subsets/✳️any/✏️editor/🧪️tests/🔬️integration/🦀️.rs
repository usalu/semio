//! 🔬️ Forms editor integration laws.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_s_artifact_forms_forms_forms::*;
pub use semio_framework_artifact_playbook_playbook::PlaybookStep as FormStep;

#[path = "../🧰️context/🦀️.rs"]
pub mod context;

pub mod editor {
    pub mod forms {
        pub use semio_s_artifact_forms_forms_forms::editor::forms::*;
        pub mod unit_tests { pub use crate::context; }
    }
}

#[path = "../🔬️unit/🦀️.rs"]
mod editor_laws;
#[path = "../🧪️field-transactions/🦀️.rs"]
mod field_transaction_tests;
#[path = "../../🎮️commands/✅️submit/🧪️tests/🦀️.rs"]
mod submission_tests;
#[path = "../../🎭️modes/📝️blueprint/🪟️windows/▶️try/🧪️tests/🔬️unit/🦀️.rs"]
mod try_window_tests;
#[path = "../../📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs"]
mod document_panel_tests;
#[path = "../🚪️archive-door/🦀️.rs"]
mod archive_door_tests;
