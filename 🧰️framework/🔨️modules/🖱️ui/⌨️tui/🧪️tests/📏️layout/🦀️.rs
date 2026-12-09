//! 📏️ Subject adapter of the layout case: the scene of the terminal ui lays out a row and a column whose children are hidden and shown again, and answers with the rectangles.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py — the oracle adapter, which lays out the same container with Taffy
//! @see https://github.com/DioxusLabs/taffy

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_styling::appearance::AppearanceName;
    use semio_ui_tui_core::geometry::{Rect, Size};
    use semio_ui_tui_core::theme::{Role, Theme};
    use semio_ui_tui_engine::Tui;
    use semio_ui_tui_frame::layout::{Constraint, Dimension, Direction};
    use semio_ui_tui_frame::scene::{Node, NodeContent};
    use semio_ui_tui_widgets::widget::{Align, LabelState, WidgetState};

    const FIXTURE: &str = "shared://📏️layout/🔣️.json";

    fn number(value: impl Into<f64>) -> Json {
        Json::Number(value.into())
    }

    fn int(value: Option<&Json>) -> usize {
        match value {
            Some(Json::Number(found)) => *found as usize,
            _ => 0,
        }
    }

    fn numbers(value: &Json) -> Vec<usize> {
        match value {
            Json::Array(items) => items.iter().map(|item| int(Some(item))).collect(),
            _ => Vec::new(),
        }
    }

    fn rect_json(rect: Rect) -> Json {
        Json::Array(vec![number(rect.x), number(rect.y), number(rect.width), number(rect.height)])
    }

    fn label() -> WidgetState {
        WidgetState::Label(LabelState { text: "static".into(), align: Align::Left, role: Role::Foreground })
    }

    pub fn hidden_children_reserve_nothing(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(FIXTURE)?;
        let size = document.array("size");
        let (width, height) = (int(size.first()) as u16, int(size.get(1)) as u16);
        let (gap, fixed, count) = (int(document.get("gap")) as u16, int(document.get("fixed")) as u16, int(document.get("count")));
        let mut projection = Vec::new();
        for name in document.array("directions") {
            let row = matches!(&name, Json::String(found) if found == "row");
            let direction = if row { Direction::Row } else { Direction::Column };
            let mut tui = Tui::new(Size { width, height }, Theme::new(AppearanceName::Dark));
            let root = tui.scene.root();
            tui.scene.node_mut(root).set_constraint(Constraint { direction, gap, ..Default::default() });
            let nodes: Vec<_> = (0..count)
                .map(|index| {
                    let id = tui.scene.add(root, Node::new(NodeContent::Widget(label())));
                    let constraint = if index == 0 {
                        Constraint { width: if row { Dimension::Cells(fixed) } else { Dimension::Weight(1) }, height: if row { Dimension::Weight(1) } else { Dimension::Cells(fixed) }, ..Default::default() }
                    } else {
                        Constraint { width: Dimension::Weight(1), height: Dimension::Weight(1), ..Default::default() }
                    };
                    tui.scene.node_mut(id).set_constraint(constraint);
                    id
                })
                .collect();
            let grandchild = tui.scene.add(nodes[1], Node::new(NodeContent::Widget(label())));
            for hidden in document.array("hidden").iter().map(numbers) {
                for (index, id) in nodes.iter().enumerate() {
                    tui.scene.node_mut(*id).set_visible(!hidden.contains(&index));
                }
                tui.layout();
                let rects = nodes.iter().map(|id| rect_json(tui.scene.rect(*id))).collect();
                let empty = if hidden.contains(&1) { Json::Bool(tui.scene.rect(grandchild) == Rect::default()) } else { Json::Null };
                projection.push(Json::Object(vec![
                    ("direction".to_string(), Json::String(if row { "row" } else { "column" }.to_string())),
                    ("hidden".to_string(), Json::Array(hidden.iter().map(|index| number(*index as f64)).collect())),
                    ("rects".to_string(), Json::Array(rects)),
                    ("grandchildEmpty".to_string(), empty),
                ]));
            }
        }
        Ok(Outcome::projection(Json::Array(projection)))
    }
}

/// 🧪️ Subject role only — the oracle is Taffy through `stretchable` in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built.subject("hidden-children-reserve-nothing", subject::hidden_children_reserve_nothing);
    built
}
