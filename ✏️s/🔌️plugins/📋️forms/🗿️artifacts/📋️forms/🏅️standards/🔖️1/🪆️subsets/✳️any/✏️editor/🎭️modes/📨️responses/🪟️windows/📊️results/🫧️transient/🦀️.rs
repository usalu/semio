//! 🫧️ What one Responses window shows: view, search, sort, position and the statistics computed for it.

use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct FormsResultsWindowTransient {
    pub view: String,
    pub search: String,
    pub sort: String,
    pub sort_page: u32,
    pub oldest_first: bool,
    pub index: u32,
    pub column: u32,
    pub stamp: String,
    pub report: String,
    pub matched: String,
}

semio_framework_value::artifact_retire_struct!(FormsResultsWindowTransient { view, search, sort, sort_page, oldest_first, index, column, stamp, report, matched });

semio_plugin::transient_root! {
    state: FormsResultsWindowTransient,
    mutation: FormsResultsWindowTransientMutation,
    diff: FormsResultsWindowTransientDiff,
    owner: "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🫧️transient",
    kind: "set-window-transient",
    display_name: "Set Forms Responses Window Transient",
    payload_schema: "forms.results-window-transient",
    envelope: "s.forms.forms.results-window-transient",
    extension: "formsresultswindowtransient",
    fields: { view: String, search: String, sort: String, sort_page: u32, oldest_first: bool, index: u32, column: u32, stamp: String, report: String, matched: String },
}

semio_plugin::window_transient_owners! {
    state: FormsResultsWindowTransient,
    mutation: FormsResultsWindowTransientMutation,
    windows: {
        FormsResultsWindowTransientOwner => super::WINDOW,
    },
}
