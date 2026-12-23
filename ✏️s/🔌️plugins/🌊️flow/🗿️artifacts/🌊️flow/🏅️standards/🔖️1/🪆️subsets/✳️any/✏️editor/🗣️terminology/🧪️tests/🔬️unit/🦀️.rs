use semio_ui_locale::Label;
use crate::editor::flow::terminology::*;

#[semio_framework_async_macros::async_test]
async fn labels_resolve_native_english_and_german_from_the_config_locale() {
    assert_eq!(flow_play_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).synapses.as_str(), "Synapses");
    assert_eq!(flow_play_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native)).synapses.as_str(), "Synapsen");
}

