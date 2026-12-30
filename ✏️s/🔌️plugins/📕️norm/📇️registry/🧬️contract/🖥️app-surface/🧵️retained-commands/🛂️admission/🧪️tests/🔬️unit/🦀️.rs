//! 🧪️ Laws of the admission before the store on the typed toy document of the edit rules.

use super::*;
use semio_os_kernel::MutationOutcome;

#[path = "../../../../✏️edit-rules/🎮️commands/🧪️tests/🧫️model/🦀️.rs"]
mod model;
use model::{document, Configuration, Operation};

fn replace(a: f64) -> Operation {
    Operation::Replace(Configuration { a, ..document().configuration })
}

fn admitted(mutations: Vec<Operation>) -> Result<usize, (String, String)> {
    admit_before_store(&document(), Emit::mutations(mutations)).map(|emit| emit.artifact_mutations.len()).map_err(|fault| (fault.code.0, fault.message))
}

/// 🚫️ One refused mutation refuses the command, alone or behind an admitted one, and carries the mutation's text.
#[test]
fn a_refused_mutation_commits_nothing_alone_or_second_of_two() {
    for (mutations, detail) in [(vec![Operation::Fatal], "Configuration failed"), (vec![Operation::Error], "Configuration refused"), (vec![replace(3.0), Operation::Fatal], "Configuration failed")] {
        assert_eq!(admitted(mutations), Err(("norm.editor.value-refused".to_string(), detail.to_string())));
    }
}

/// ✅️ Admitted mutations, a warning included, pass unchanged.
#[test]
fn admitted_mutations_and_warnings_pass_unchanged() {
    assert_eq!(admitted(vec![replace(3.0)]), Ok(1));
    assert_eq!(admitted(vec![Operation::Warning(document().configuration), replace(4.0)]), Ok(2));
}
