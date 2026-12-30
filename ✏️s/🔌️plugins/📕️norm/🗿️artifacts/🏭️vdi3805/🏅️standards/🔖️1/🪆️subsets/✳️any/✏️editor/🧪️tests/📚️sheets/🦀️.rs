//! 📚️ The sheet law on the editor's own interaction topology; a unit test of the library, which alone holds the law.

use crate::handcrafted;
use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView};

#[test]
fn the_editor_keeps_the_selection_of_every_sheet() {
    handcrafted::sheet_selection::assert_every_row_is_kept(|snapshot| <crate::Vdi3805PlayApp as ArtifactEditor>::interaction_topology(&ArtifactView::new(snapshot, &semio_plugin::HistoryView::empty()), &ConfigView { snapshot: &semio_plugin::NoConfig::default(), window: None }).expect("topology"));
}
