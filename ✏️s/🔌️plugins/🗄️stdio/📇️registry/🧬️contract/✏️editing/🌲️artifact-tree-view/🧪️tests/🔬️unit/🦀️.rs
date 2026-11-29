use super::*;
use semio_framework_value::{DslValue, ValueShape};
use semio_plugin::{TreeWindowRequest, ViewModel, TREE_WINDOW_PATH_SEPARATOR};
use semio_s_artifact_stdio_contract_editing::{ARTIFACT_TREE_BODY_KEY, ARTIFACT_TREE_GRANULARITY};

/// 🏟️ Holds the real UI value arena Source for one rendering law; see [`semio_ui_contract_values::testkit::UiArenaFixture`].
struct TreeUiArena(Option<semio_ui_contract_values::testkit::UiArenaFixture>);

/// 🚪️ Opens the arena for one rendering law.
fn ui_arena() -> TreeUiArena {
    TreeUiArena(Some(semio_ui_contract_values::testkit::UiArenaFixture::new()))
}

/// 🧹️ Retires every built-child page the law dropped, so the arena closes with no borrowed descendants; see [`ui_contract::close_built_node_page_one`].
impl Drop for TreeUiArena {
    fn drop(&mut self) {
        for _ in 0..1_000_000 {
            if ui_contract::close_built_node_page_one() {
                break;
            }
        }
        drop(self.0.take());
    }
}

/// 🧱️ A snapshot type that only parameterises a details provider built from a value.
struct NativeLazySnapshot;

impl ToValue for NativeLazySnapshot {
    fn to_value(&self) -> DslValue {
        panic!("the artifact tree must not materialize a native snapshot")
    }

    fn value_shape_at_path(&self, _path: &[&str]) -> Result<ValueShape, semio_framework_value::ValueError> {
        Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "unknown test path"))
    }
}

impl ArtifactDsl for NativeLazySnapshot {
    const EXTENSION: &'static str = "lazy-tree-test";

    fn parse_dsl(_text: &str) -> Result<Self, semio_os_kernel::TextError> {
        Ok(Self)
    }

    fn print_dsl(&self) -> String {
        "lazy-tree-test".into()
    }
}

/// 🖼️ A details provider whose single `pixels` array holds `count` numbers it never materializes.
struct LazyPixels {
    count: usize,
}

impl SnapshotDetailsProvider for LazyPixels {
    fn value(&self, path: &[SnapshotDetailPathSegment]) -> Option<SnapshotDetailValue> {
        match path {
            [] => Some(SnapshotDetailValue::Object),
            [SnapshotDetailPathSegment::Key(key)] if key == "pixels" => Some(SnapshotDetailValue::Array),
            [SnapshotDetailPathSegment::Key(key), SnapshotDetailPathSegment::Index(index)] if key == "pixels" && *index < self.count => Some(SnapshotDetailValue::Number(Number::UInt((*index % 256) as u64))),
            _ => None,
        }
    }

    fn child_count(&self, path: &[SnapshotDetailPathSegment]) -> usize {
        match path {
            [] => 1,
            [SnapshotDetailPathSegment::Key(key)] if key == "pixels" => self.count,
            _ => 0,
        }
    }

    fn object_key(&self, path: &[SnapshotDetailPathSegment], index: usize) -> Option<String> {
        (path.is_empty() && index == 0).then(|| "pixels".into())
    }
}

fn contains_key(node: &BuiltNode, key: &str) -> bool {
    node.key.as_str() == key || node.children.iter().any(|child| contains_key(child, key))
}

fn find_key<'a>(node: &'a BuiltNode, key: &str) -> Option<&'a BuiltNode> {
    (node.key.as_str() == key).then_some(node).or_else(|| node.children.iter().find_map(|child| find_key(child, key)))
}

include!("🌳️artifact-tree-laws/🦀️.rs");

include!("🗂️artifact-tree-specs-laws/🦀️.rs");
