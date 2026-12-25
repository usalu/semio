//! 📥️ Merge an opened table or form file into the form as one undoable edit, reporting every row it could not use.
use crate::editor::forms::commands::export_table;
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::mutations::question_edit_mutations;
use crate::{op::FormMutation, FormStep, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, ViewModel};
use semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::{import_file, Merged, TableIssue};

#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-table-file")]
pub struct ImportTableFile {
    pub name: String,
    pub payload: String,
}

fn fault(detail: impl std::fmt::Display) -> Fault {
    Fault::from(format!("forms-table-import-invalid: {detail}"))
}

/// 📥️ The file the shell opened (raw text, or a `data:…;base64,…` url) as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| fault("data url without a payload"))?;
    if header.ends_with(";base64") {
        semio_framework_io_base64::base64_standard_decode(body.trim().as_bytes()).map_err(fault)
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 🧮️ The merged document of the file `name`, or the fault that refuses the whole file.
pub fn merge(snapshot: &FormsSnapshot, name: &str, bytes: &[u8]) -> Result<Merged, Fault> {
    import_file(snapshot, name, bytes).map_err(|issue: TableIssue| fault(issue.en))
}

fn step_of<'a>(steps: &'a [FormStep], question: &str) -> Option<&'a FormStep> {
    steps.iter().find(|step| step.blocks.iter().any(|block| block.id == question))
}

/// 🧬️ The mutations that carry `base` to `merged`; a merge never deletes, so none of them does.
pub fn import_mutations(base: &FormsSnapshot, merged: &Merged) -> Vec<FormMutation> {
    use crate::mutations::{change_form_title, change_step_description, commit_response, create_block, create_step, move_block_to_step, rename_step, reorder_step};
    let mut current = base.definition.steps.clone();
    let mut mutations = Vec::new();
    if merged.title != base.title {
        mutations.push(FormMutation::ChangeFormTitle(change_form_title::mutation::ChangeFormTitle { new_title: merged.title.clone(), expected: None }));
    }
    for step in &merged.steps {
        match current.iter_mut().find(|existing| existing.id == step.id) {
            None => {
                let empty = FormStep { blocks: Vec::new(), ..step.clone() };
                current.push(empty.clone());
                mutations.push(FormMutation::CreateStep(create_step::mutation::CreateStep { step: empty, index: None }));
            }
            Some(existing) => {
                if existing.title != step.title {
                    existing.title.clone_from(&step.title);
                    mutations.push(FormMutation::RenameStep(rename_step::mutation::RenameStep { id: step.id.clone(), new_title: step.title.clone(), expected: None }));
                }
                if existing.description != step.description {
                    existing.description.clone_from(&step.description);
                    mutations.push(FormMutation::ChangeStepDescription(change_step_description::mutation::ChangeStepDescription { id: step.id.clone(), new_description: step.description.clone(), expected: None }));
                }
            }
        }
    }
    for step in &merged.steps {
        for question in &step.blocks {
            let from = step_of(&current, &question.id).map(|step| step.id.clone());
            match from {
                None => {
                    mutations.push(FormMutation::CreateBlock(create_block::mutation::CreateBlock { step_id: step.id.clone(), block: question.clone(), index: None }));
                    current.iter_mut().filter(|existing| existing.id == step.id).for_each(|existing| existing.blocks.push(question.clone()));
                }
                Some(from) => {
                    let before = current.iter().flat_map(|step| &step.blocks).find(|block| block.id == question.id).expect("the question was just found").clone();
                    if from != step.id {
                        mutations.push(FormMutation::MoveBlockToStep(move_block_to_step::mutation::MoveBlockToStep { step_id: from, block_id: question.id.clone(), to_step_id: step.id.clone(), before_id: None }));
                        current.iter_mut().for_each(|existing| existing.blocks.retain(|block| block.id != question.id));
                        current.iter_mut().filter(|existing| existing.id == step.id).for_each(|existing| existing.blocks.push(before.clone()));
                    }
                    mutations.extend(question_edit_mutations(&step.id, &before, question));
                    current.iter_mut().flat_map(|existing| &mut existing.blocks).filter(|block| block.id == question.id).for_each(|block| block.clone_from(question));
                }
            }
        }
    }
    for step in &merged.steps {
        let Some(existing) = current.iter_mut().find(|existing| existing.id == step.id) else { continue };
        for (index, question) in step.blocks.iter().enumerate() {
            let Some(at) = existing.blocks.iter().position(|block| block.id == question.id) else { continue };
            if at != index {
                let before_id = existing.blocks.get(index).map(|block| block.id.clone());
                let block = existing.blocks.remove(at);
                existing.blocks.insert(index, block);
                mutations.push(FormMutation::MoveBlockToStep(move_block_to_step::mutation::MoveBlockToStep { step_id: step.id.clone(), block_id: question.id.clone(), to_step_id: step.id.clone(), before_id }));
            }
        }
    }
    for (index, step) in merged.steps.iter().enumerate() {
        let Some(at) = current.iter().position(|existing| existing.id == step.id) else { continue };
        if at != index {
            let before_id = current.get(index).map(|existing| existing.id.clone());
            let moved = current.remove(at);
            current.insert(index, moved);
            mutations.push(FormMutation::ReorderStep(reorder_step::mutation::ReorderStep { id: step.id.clone(), before_id }));
        }
    }
    mutations.extend(merged.responses.iter().map(|response| FormMutation::CommitResponse(commit_response::mutation::CommitResponse { response: response.clone(), index: None, restore: Some(true) })));
    mutations
}

/// 📦️ The one edit of a merge, and in a window the notice of what did not survive it.
pub fn edit(base: &FormsSnapshot, name: &str, merged: &Merged, view: Option<&ViewModel>) -> Emit<FormMutation, FormsConfigMutation> {
    let mut emit = Emit::mutations(import_mutations(base, merged));
    emit.effects.extend(export_table::notice(name, &merged.issues, view));
    emit
}

pub fn handle(payload: &ImportTableFile, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let merged = merge(doc.snapshot, &payload.name, &opened_file_bytes(&payload.payload)?)?;
    Ok(edit(doc.snapshot, &payload.name, &merged, None))
}
