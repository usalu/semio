use crate::editor::flow::editor_vocabulary::{FLOW_PLAY_WINDOW_GENERATE_FORM, FLOW_PLAY_WINDOW_GENERATE_PREVIEW, FLOW_PLAY_WINDOW_GENERATIONS};
#[allow(unused_imports)]
use crate::editor::flow::modes::generate::windows::{form, generations, preview};
#[allow(unused_imports)]
use semio_plugin::create_default_layout;
#[allow(unused_imports)]
use semio_plugin::create_named_layout;
#[allow(unused_imports)]
use semio_plugin::ActionKind;
#[allow(unused_imports)]
use semio_plugin::CommandDefinition;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::ModeDefinition;
#[allow(unused_imports)]
use semio_plugin::NamedLayout;
use crate::editor::flow::modes::generate::*;

#[semio_framework_async_macros::async_test]
async fn the_named_layout_lists_all_three_generate_windows() {
    let profile = layout();
    assert_eq!(definition().layout_id.as_deref(), Some(profile.id.as_str()));
    let root = serde_json::to_value(&profile.layout).unwrap();
    assert_eq!(root["root"]["axis"], "horizontal");
    let panes = root["root"]["children"].as_array().unwrap();
    let declared: Vec<_> = panes.iter().map(|pane| (pane["children"][0]["windowKindId"].as_str().unwrap(), pane["size"].as_f64().unwrap())).collect();
    assert_eq!(declared, [(FLOW_PLAY_WINDOW_GENERATIONS, 0.22), (FLOW_PLAY_WINDOW_GENERATE_FORM, 0.43), (FLOW_PLAY_WINDOW_GENERATE_PREVIEW, 0.35)]);
}

#[semio_framework_async_macros::async_test]
async fn generation_commands_are_owned_by_the_generate_mode() {
    let mode = definition();
    assert_eq!(mode.commands.iter().map(|command| command.id.as_str()).collect::<Vec<_>>(), ["addGeneration", "removeGeneration", "selectGeneration", "renameGeneration", "updateGenerationValues"]);
    assert!(mode.commands.iter().all(|command| !command.in_palette));
}
