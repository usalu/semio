//! 🔀️ Archive restore, merge, and copy retain distinct intent and identity.

use semio_plugin_document_media::{ArchiveCopyRoot, ArchiveLoadIntent};

#[test]
fn merge_flag_selects_only_restore_or_merge() {
    assert_eq!(ArchiveLoadIntent::from_merge(false), ArchiveLoadIntent::Restore);
    assert_eq!(ArchiveLoadIntent::from_merge(true), ArchiveLoadIntent::Merge);
    assert_ne!(ArchiveLoadIntent::Copy, ArchiveLoadIntent::from_merge(false));
    assert_ne!(ArchiveLoadIntent::Copy, ArchiveLoadIntent::from_merge(true));
}

#[test]
fn archive_copy_only_remaps_the_selected_root_to_a_fresh_identity() {
    assert!(ArchiveCopyRoot::new("", "copy", 9).is_none());
    assert!(ArchiveCopyRoot::new("source", "", 9).is_none());
    assert!(ArchiveCopyRoot::new("source", "source", 9).is_none());

    let root = ArchiveCopyRoot::new("source", "copy", 9).expect("fresh root identity");
    assert_eq!(root.destination_for("source"), Some("copy"));
    assert_eq!(root.destination_for("source/child"), None);
    assert_eq!(root.destination_for("copy"), None);
    assert!(root.matches_destination("copy", 9));
    assert!(!root.matches_destination("copy", 8));
    assert!(!root.matches_destination("source", 9));
}
