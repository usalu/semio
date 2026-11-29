//! 🧱️ Unit tests of window-kits-rich; the work package moves the tests of its sources here.
use crate::tree_kit::{tree_window_indexed_item, tree_window_indexed_section, TreeWindows};
use semio_framework::{TreeWindowRequest, ViewModel};
use semio_plugin_interaction::{ui_assembly_error, UiAssemblyResult};
use semio_ui_contract::{BuiltNode, Buildable, HasBase, HasChildren, Label, TREE_WINDOW_BODY_NODE_BUDGET, TREE_WINDOW_PATH_SEPARATOR};
use semio_ui_locale::{Locale, Terminology};

/// 🏟️ Holds the real UI value arena Source for one law; see [`semio_ui_contract_values::testkit::UiArenaFixture`].
struct Arena(Option<semio_ui_contract_values::testkit::UiArenaFixture>);

impl Drop for Arena {
    fn drop(&mut self) {
        for _ in 0..1_000_000 {
            if semio_ui_contract::close_built_node_page_one() {
                break;
            }
        }
        drop(self.0.take());
    }
}


fn chrome_level(windows: &TreeWindows<'_>, depth: usize, index: usize, chrome: usize, deepest: usize) -> UiAssemblyResult<BuiltNode> {
    let id = if index == 0 { format!("n{depth}") } else { format!("n{depth}.{index}") };
    let label = Label::try_from(id.clone()).map_err(|_| ui_assembly_error("fixture.label"))?;
    let mut item = semio_ui_contract::tree_item(label).default_open(false).try_id(&id).map_err(|_| ui_assembly_error("fixture.id"))?;
    if windows.is_open(&id, false) {
        let mut column = semio_ui_contract::column().try_id(format!("{id}-chrome")).map_err(|_| ui_assembly_error("fixture.chrome"))?;
        for index in 0..chrome {
            let part = semio_ui_contract::column().try_id(format!("{id}-chrome-{index}")).map_err(|_| ui_assembly_error("fixture.chrome"))?.try_build().map_err(|_| ui_assembly_error("fixture.chrome"))?;
            column = column.try_child(part).map_err(|_| ui_assembly_error("fixture.chrome"))?;
        }
        item = item.try_child(column.try_build().map_err(|_| ui_assembly_error("fixture.chrome"))?).map_err(|_| ui_assembly_error("fixture.chrome"))?;
    }
    tree_window_indexed_item(windows, item, &id, false, 400, |index| {
        if depth < deepest {
            return chrome_level(windows, depth + 1, index, chrome, deepest);
        }
        let label = Label::try_from(format!("leaf-{index}")).map_err(|_| ui_assembly_error("fixture.label"))?;
        semio_ui_contract::tree_item(label).try_id(format!("leaf-{index}")).map_err(|_| ui_assembly_error("fixture.id"))?.try_build().map_err(|_| ui_assembly_error("fixture.leaf"))
    })
}

fn node_count(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(node_count).sum::<usize>()
}

/// 🧷️ An ancestor row whose own chrome the ledger cannot pay keeps its place while the windows nested in it give way, and the whole tree stays within the body ledger.
#[test]
fn ancestors_whose_own_chrome_the_ledger_cannot_pay_stay_while_their_nested_windows_give_way() {
    let _arena = Arena(Some(semio_ui_contract_values::testkit::UiArenaFixture::new()));
    let mut path = String::new();
    let tree_windows = ["s0", "n0", "n1", "n2", "n3"].iter().zip([1u32, 4, 3, 2, 60]).map(|(key, rows)| {
        if !path.is_empty() {
            path.push_str(TREE_WINDOW_PATH_SEPARATOR);
        }
        path.push_str(key);
        TreeWindowRequest { body_key: "body".into(), node_key: path.clone(), open: Some(true), offset: 0, rows }
    }).collect();
    let view = ViewModel { tree_windows, ..ViewModel::new(Locale::En, Terminology::Native) };
    let windows = TreeWindows::for_body(&view, "body");
    let root = tree_window_indexed_section(&windows, "s0", Label::try_from("s0").expect("label"), true, 1, |_| chrome_level(&windows, 0, 0, 14, 3)).expect("nested chrome levels");
    let mut node = &root;
    node = node.children.iter().find(|child| child.key.as_str() == "n0").expect("the outermost row kept its place");
    for depth in 1..=3 {
        node = node.children.iter().find(|child| child.key.as_str() == format!("n{depth}")).unwrap_or_else(|| panic!("ancestor n{depth} kept its row"));
    }
    assert!(node.children.iter().any(|child| child.key.as_str().starts_with("leaf-")), "the deepest window keeps a bounded run of rows");
    assert!(node_count(&root) <= TREE_WINDOW_BODY_NODE_BUDGET, "the ledger pays for every record: {} > {TREE_WINDOW_BODY_NODE_BUDGET}", node_count(&root));
}

fn heavy_item(id: &str, fillers: usize) -> UiAssemblyResult<semio_ui_contract::TreeItemBuilder> {
    let mut item = semio_ui_contract::tree_item(Label::try_from(id).map_err(|_| ui_assembly_error("fixture.label"))?).try_id(id).map_err(|_| ui_assembly_error("fixture.id"))?;
    for index in 0..fillers {
        let leaf = semio_ui_contract::tree_item(Label::try_from("x").map_err(|_| ui_assembly_error("fixture.label"))?).try_id(format!("{id}-{index}")).map_err(|_| ui_assembly_error("fixture.id"))?.try_build().map_err(|_| ui_assembly_error("fixture.leaf"))?;
        item = item.try_child(leaf).map_err(|_| ui_assembly_error("fixture.child"))?;
    }
    Ok(item)
}

/// 🧷️ A window nested in an enclosing row gives way to that row's own uncharged chrome and to the row after it instead of dropping both.
#[test]
fn a_nested_window_leaves_its_enclosing_row_and_the_row_after_it_their_own_price() {
    let _arena = Arena(Some(semio_ui_contract_values::testkit::UiArenaFixture::new()));
    let windows = TreeWindows::unhosted();
    let section = tree_window_indexed_section(&windows, "root", Label::try_from("Root").expect("label"), true, 2, |index| {
        if index == 0 {
            tree_window_indexed_item(&windows, heavy_item("parent", 20)?, "parent-children", true, 48, |child| heavy_item(&format!("child-{child}"), 20)?.try_build().map_err(|_| ui_assembly_error("fixture.child-build")))
        } else {
            heavy_item("tail", 1)?.try_build().map_err(|_| ui_assembly_error("fixture.tail-build"))
        }
    })
    .expect("nested windowed section");
    assert_eq!(section.children.len(), 2, "the enclosing row and the row after it must both be materialised");
    assert!(section.children[0].children.len() > 20, "the enclosing row keeps its own chrome and some nested rows");
    assert!(node_count(&section) <= TREE_WINDOW_BODY_NODE_BUDGET, "the ledger pays for every record: {} > {TREE_WINDOW_BODY_NODE_BUDGET}", node_count(&section));
}
