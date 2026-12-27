//! 🖍️ The marks a tool shows over a window while it works: how a mark is drawn, what it is, the mark itself and the preview of a tool, shared by the gestures and by the windows that paint them.

use crate::editor::bim::gestures::plane::P;
use value_derive::{FromValue, ToValue};

//#region 🔖️Marks
/// 🖌️ How a mark is drawn.
#[derive(semio_framework_value::RetireOwned, Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
pub enum Style {
    Ghost,
    Guide,
    Snap,
    Handle,
    Warning,
    Selection,
}

/// 🔷️ What a mark is.
#[derive(semio_framework_value::RetireOwned, Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
pub enum Shape {
    Path,
    Dot,
    Label,
    Snap,
}

/// 🫧️ One mark over a window: a path (flat `x, y` pairs), a dot, a text label at the first point or a snap marker named by its kind in `text`. A 3D window lifts a path to the `heights`
/// of its points when it has one per point, else lays it on the working plane.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Mark {
    pub shape: Shape,
    pub style: Style,
    pub closed: bool,
    pub points: Vec<f64>,
    pub text: String,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub heights: Vec<f64>,
}

impl Mark {
    pub fn path(points: &[P], closed: bool, style: Style) -> Self {
        Self { shape: Shape::Path, style, closed, points: points.iter().flatten().copied().collect(), text: String::new(), heights: Vec::new() }
    }

    pub fn dot(at: P, style: Style) -> Self {
        Self { shape: Shape::Dot, style, closed: false, points: at.to_vec(), text: String::new(), heights: Vec::new() }
    }

    pub fn label(at: P, text: impl Into<String>) -> Self {
        Self { shape: Shape::Label, style: Style::Guide, closed: false, points: at.to_vec(), text: text.into(), heights: Vec::new() }
    }

    /// 🗼️ An upright line over the plan point `at` from the height `low` to `high`, for a 3D window.
    pub fn post(at: P, low: f64, high: f64, style: Style) -> Self {
        Self { shape: Shape::Path, style, closed: false, points: [at, at].iter().flatten().copied().collect(), text: String::new(), heights: vec![low, high] }
    }

    pub fn corners(&self) -> Vec<P> {
        self.points.chunks_exact(2).map(|pair| [pair[0], pair[1]]).collect()
    }
}

/// 🔤️ A text being edited where it stands: the annotation or space, the place in surface coordinates, the text it had, whether it may break into lines and the name a screen reader gives the field.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct TextEdit {
    pub element: String,
    pub at: Vec<f64>,
    pub text: String,
    pub multiline: bool,
    pub name: String,
}

/// 🫧️ The marks a tool shows over its window, and whether a gesture is running: a step is placed or something is held, so the shell's gesture keys belong to the window.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Preview {
    pub marks: Vec<Mark>,
    #[value(default)]
    pub running: bool,
    #[value(default)]
    pub surface: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub edit: Option<TextEdit>,
}

impl Preview {
    pub fn of(marks: Vec<Mark>) -> Self {
        Self { marks, running: false, surface: false, edit: None }
    }

    pub fn is_empty(&self) -> bool {
        self.marks.is_empty()
    }
}

//#endregion 🔖️Marks
