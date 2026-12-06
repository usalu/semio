//! 🧪 Tree JSON output contracts.

use super::*;
use std::io::{self, Write};

#[test]
fn tree_json_writes_incrementally_with_one_line_terminator() {
    let case: Json = serde_json::from_str(include_str!("json-output.json")).unwrap();
    let mut root = semio_framework_repo_tree::tree_node(TreeNodeKind::Category, "", ".", "");
    root.children = Some((0..case["children"].as_u64().unwrap()).map(|index| {
        semio_framework_repo_tree::tree_node(TreeNodeKind::File, &index.to_string(), case["label"].as_str().unwrap(), "")
    }).collect());
    #[derive(Default)]
    struct Capture { bytes: Vec<u8>, largest: usize }
    impl Write for Capture {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.largest = self.largest.max(bytes.len());
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }
    let mut capture = Capture::default();
    write_tree_output(&mut capture, &root, Format::Json).unwrap();
    let mut expected = serde_json::to_vec(&root).unwrap();
    expected.push(case["lineTerminator"].as_u64().unwrap() as u8);
    assert_eq!(capture.bytes, expected);
    let limit = case["maximumBatchBytes"].as_u64().unwrap() as usize;
    assert!(capture.bytes.len() > limit && capture.largest <= limit);
}

#[test]
fn tree_json_preserves_the_sink_error_kind() {
    struct Closed(io::ErrorKind);
    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> { Err(self.0.into()) }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }
    let root = semio_framework_repo_tree::tree_node(TreeNodeKind::Category, "", ".", "");
    for kind in [io::ErrorKind::BrokenPipe, io::ErrorKind::PermissionDenied] {
        assert_eq!(write_tree_output(&mut Closed(kind), &root, Format::Json).unwrap_err().kind(), kind);
    }
}
