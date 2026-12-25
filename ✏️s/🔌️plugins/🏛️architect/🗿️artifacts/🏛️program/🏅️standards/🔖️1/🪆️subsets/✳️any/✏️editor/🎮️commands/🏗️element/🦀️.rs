//! 🏗️ Architect play app commands — the program element shortcut: add and remove a room-shaped
//! element (removing one also clears every adjacency touching it).

pub mod add_element {
    use crate::standards::v1::subsets::any::schema::registers::catalog::RegisterRow;
    use crate::editor::architect::catalog::default_element;
    use crate::editor::architect::config::{ArchitectConfig, ArchitectConfigMutation};
    use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
    use crate::standards::v1::subsets::any::schema::mutations as leaves;
    use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
    
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-element")]
    pub struct AddElement {
        pub name: String,
    }

    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the new element used to also
    /// become the selection here — selection is framework-owned `InteractionState` now, only ever
    /// mutated by the framework's own injected `interactionSelect` handling, never by an app
    /// command's `Emit` (mirrors note's `add-block`).
    pub fn handle(payload: &AddElement, _doc: &ArtifactView<'_, ProgramSnapshot>, _cfg: &ConfigView<'_, ArchitectConfig>) -> Result<Emit<ProgramMutation, ArchitectConfigMutation>, Fault> {
        let element = default_element(payload.name.clone());
        Ok(Emit::mutations(vec![ProgramMutation::CreateRegisterRow(leaves::create_register_row::CreateRegisterRow { row: RegisterRow::ProgramElement(element), index: None })]))
    }
}

pub mod remove_element {
    use crate::standards::v1::subsets::any::schema::registers::catalog::RegisterKey;
    use crate::editor::architect::config::{ArchitectConfig, ArchitectConfigMutation};
    use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
    use crate::standards::v1::subsets::any::schema::mutations as leaves;
    use crate::standards::v1::subsets::any::schema::{kernel::EntityId, snapshot::ProgramSnapshot};
    
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};

    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "remove-element")]
    pub struct RemoveElement {
        pub element_id: String,
    }

    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: no longer prunes the deleted id
    /// out of a config-owned selection — the framework owns pruning of the "program" domain's
    /// selection now (`validate_state`, run after every dispatch).
    pub fn handle(payload: &RemoveElement, doc: &ArtifactView<'_, ProgramSnapshot>, _cfg: &ConfigView<'_, ArchitectConfig>) -> Result<Emit<ProgramMutation, ArchitectConfigMutation>, Fault> {
        let program = doc.snapshot;
        let element_id = &payload.element_id;
        if !program.elements.iter().any(|element| &element.header.id.0 == element_id) {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("mutation.target-missing"), format!("removeElement found no program element \"{element_id}\"")));
        }
        let mut operations = vec![ProgramMutation::DeleteRegisterRow(leaves::delete_register_row::DeleteRegisterRow { register: RegisterKey::ProgramElement, id: EntityId(element_id.clone()) })];
        for adjacency in program.adjacencies.iter().filter(|row| &row.element_a_id.0 == element_id || &row.element_b_id.0 == element_id) {
            operations.push(ProgramMutation::DisconnectAdjacency(leaves::disconnect_adjacency::DisconnectAdjacency { id: adjacency.header.id.clone() }));
        }
        Ok(Emit::mutations(operations))
    }
}
