use crate::editor::forms::commands::import_table_file::ImportTableFile;
use crate::editor::forms::unit_tests::context::{dispatch, forms_app};
use crate::editor::forms::FormsCommand;
use crate::forms_steps;

const EDIT: &str = "id,stepId,stepTitle,label,kind\r\nimported-b,imported,Imported,Second,text\r\nimported-a,imported,Imported,First,number\r\nbroken,imported,Imported,No kind,\r\n";

/// 📥️ One import is one edit: it adds the rows it can read, keeps every existing step, and importing the same file again changes nothing.
#[semio_framework_async_macros::async_test]
async fn importing_a_definition_file_merges_it_into_the_form() {
    let mut app = forms_app().await;
    let before = forms_steps(&app.snapshot().expect("projection"));
    let command = FormsCommand::ImportTableFile(ImportTableFile { name: "edit.csv".into(), payload: EDIT.into() });
    dispatch(&mut app, command.clone()).await;
    let after = forms_steps(&app.snapshot().expect("projection"));
    assert_eq!(after[..before.len()], before[..]);
    let imported = after.iter().find(|step| step.id == "imported").expect("the imported step");
    assert_eq!(imported.blocks.iter().map(|block| block.id.as_str()).collect::<Vec<_>>(), ["imported-b", "imported-a"]);
    dispatch(&mut app, command).await;
    assert_eq!(forms_steps(&app.snapshot().expect("projection")), after);
}
