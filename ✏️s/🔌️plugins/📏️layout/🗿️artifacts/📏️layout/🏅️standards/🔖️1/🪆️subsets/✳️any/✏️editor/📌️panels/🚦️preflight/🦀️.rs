//! 🚦️ Layout play app panel — preflight: overset text, missing assets, and other publish blockers.
//! `run_layout_preflight` has two real consumers (this panel's tree AND
//! `🎮️commands/🐚️export::export_package`'s zip manifest) but stays here rather than moving to the
//! artifact engine: it takes `&LayoutLabels`, an app-owned terminology type, and artifacts must never
//! depend on apps.
//!
//! 🪟️ The issue list is unbounded — it grows with every page × every frame — so it is a windowed
//! section: it stamps its FULL extent through `TreeWindow { total, offset }` and materialises only
//! the host's slice (`ViewModel::tree_windows`). No truncation, no `+N` row. Each issue row keeps its
//! own `focusPreflightIssue` action, an app-wide command that selects the offending frame and frames it in every
//! mounted Blueprint window; this tree binds no interaction domain.

use crate::terminology::preflight_msg;
use crate::terminology::LayoutLabels;
use semio_s_artifact_layout_layout_editor_commands::{layout_action, ui_value_map, ui_value_text};
use semio_s_artifact_layout_layout_model::Frame;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::tree_item_desc;
use semio_plugin::tree_item_with_action;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiText;
use semio_plugin::UiValue;
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Constants
pub const LAYOUT_PLAY_BODY_PREFLIGHT: &str = "layout.play.preflight";
pub const LAYOUT_PLAY_PREFLIGHT_TAB_ID: &str = "layout.panel.preflight";
pub const LAYOUT_PREFLIGHT_ROOT: &str = "layout-preflight";
pub const LAYOUT_PREFLIGHT_ISSUES: &str = "layout-preflight.issues";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(LAYOUT_PLAY_PREFLIGHT_TAB_ID.into()), label: LocalizedLabel::native("Preflight", "Preflight"), group: PanelGroup::Workbench, body_key: Some(LAYOUT_PLAY_BODY_PREFLIGHT.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🔖️Preflight
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct PreflightIssue {
    pub severity: String,
    pub code: String,
    pub message: String,
    #[value(skip_serializing_if = "Option::is_none")]
    pub object_id: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub page_id: Option<String>,
}

fn resolve_link_state(link: &semio_s_artifact_layout_layout_model::ImageLink) -> &str {
    if let Some(state) = link.state.as_deref() {
        return state;
    }
    if link.path.is_empty() || link.hash == "sha256:missing" {
        return "missing";
    }
    if link.dpi < 150 {
        return "low_resolution";
    }
    "ok"
}

/// 🗂️ First-wins id indexes of one document, built once per preflight run so every frame check is a hash lookup and the run stays linear in the document size.
struct PreflightIndex<'a> {
    links: std::collections::HashMap<&'a str, &'a semio_s_artifact_layout_layout_model::ImageLink>,
    stories: std::collections::HashMap<&'a str, &'a semio_s_artifact_layout_layout_model::TextStory>,
    paragraphs: std::collections::HashMap<&'a str, &'a semio_s_artifact_layout_layout_model::ParagraphStyle>,
    characters: std::collections::HashMap<&'a str, &'a semio_s_artifact_layout_layout_model::CharacterStyle>,
    families: std::collections::HashSet<&'a str>,
    default_paragraph: Option<&'a semio_s_artifact_layout_layout_model::ParagraphStyle>,
}

fn first_wins<'a, T>(rows: &'a [T], id: impl Fn(&'a T) -> &'a str) -> std::collections::HashMap<&'a str, &'a T> {
    let mut index = std::collections::HashMap::with_capacity(rows.len());
    for row in rows {
        index.entry(id(row)).or_insert(row);
    }
    index
}

impl<'a> PreflightIndex<'a> {
    fn new(doc: &'a LayoutSnapshot) -> Self {
        Self {
            links: first_wins(&doc.links, |link| link.id.as_str()),
            stories: first_wins(&doc.stories, |story| story.id.as_str()),
            paragraphs: first_wins(&doc.paragraph_styles, |style| style.id.as_str()),
            characters: first_wins(&doc.character_styles, |style| style.id.as_str()),
            families: doc.paragraph_styles.iter().map(|style| style.font_family.as_str()).collect(),
            default_paragraph: doc.paragraph_styles.first(),
        }
    }

    fn run_style(&self, paragraph_style_id: Option<&str>, character_style_id: Option<&str>) -> (String, f64) {
        let paragraph = paragraph_style_id.and_then(|id| self.paragraphs.get(id).copied()).or(self.default_paragraph);
        let (mut family, mut size) = paragraph.map_or_else(|| ("Layout Sans".into(), 12.0), |style| (style.font_family.clone(), style.font_size));
        if let Some(character) = character_style_id.and_then(|id| self.characters.get(id)) {
            if let Some(font_family) = &character.font_family {
                family = font_family.clone();
            }
            if let Some(font_size) = character.font_size {
                size = font_size;
            }
        }
        (family, size)
    }
}

/// 🚦️ Runs every preflight check over the document, returning the flat issue list — shared by this
/// panel's tree and the export package's zip manifest.
pub fn run_layout_preflight(doc: &LayoutSnapshot, labels: &LayoutLabels) -> Vec<PreflightIssue> {
    let index = PreflightIndex::new(doc);
    let mut issues = Vec::new();
    for page in &doc.pages {
        let resolved = semio_s_artifact_layout_layout_model::resolve_page(doc, page);
        for entry in resolved {
            let frame = &entry.frame;
            if !frame.visible() {
                continue;
            }
            let bounds = frame.bounds();
            if bounds.x < 0.0 || bounds.y < 0.0 || bounds.x + bounds.width > page.width || bounds.y + bounds.height > page.height {
                issues.push(PreflightIssue {
                    severity: "warning".into(),
                    code: "object.out_of_bounds".into(),
                    message: preflight_msg(labels.preflight_out_of_bounds, &[frame.id()]),
                    object_id: Some(frame.id().into()),
                    page_id: Some(page.id.clone()),
                });
            }
            match frame {
                Frame::Image { link_id, .. } => {
                    let link = index.links.get(link_id.as_str()).copied();
                    match link.map(resolve_link_state) {
                        Some("missing") | None => issues.push(PreflightIssue {
                            severity: "error".into(),
                            code: "asset.missing".into(),
                            message: preflight_msg(labels.preflight_asset_missing, &[frame.id()]),
                            object_id: Some(frame.id().into()),
                            page_id: Some(page.id.clone()),
                        }),
                        Some("modified") => issues.push(PreflightIssue {
                            severity: "warning".into(),
                            code: "asset.modified".into(),
                            message: preflight_msg(labels.preflight_asset_modified, &[frame.id()]),
                            object_id: Some(frame.id().into()),
                            page_id: Some(page.id.clone()),
                        }),
                        Some("low_resolution") => issues.push(PreflightIssue {
                            severity: "warning".into(),
                            code: "asset.low_resolution".into(),
                            message: preflight_msg(labels.preflight_asset_low_resolution, &[frame.id()]),
                            object_id: Some(frame.id().into()),
                            page_id: Some(page.id.clone()),
                        }),
                        _ => {}
                    }
                    if link.is_some_and(|entry| entry.proxy_data_url.is_none()) && bounds.width > 0.0 && bounds.height > 0.0 {
                        issues.push(PreflightIssue {
                            severity: "info".into(),
                            code: "image.empty_frame".into(),
                            message: preflight_msg(labels.preflight_image_empty_frame, &[frame.id()]),
                            object_id: Some(frame.id().into()),
                            page_id: Some(page.id.clone()),
                        });
                    }
                }
                Frame::Text { story_id, thread_next, .. } => {
                    let Some(story) = index.stories.get(story_id.as_str()) else {
                        issues.push(PreflightIssue {
                            severity: "error".into(),
                            code: "text.missing_story".into(),
                            message: preflight_msg(labels.preflight_text_missing_story, &[frame.id()]),
                            object_id: Some(frame.id().into()),
                            page_id: Some(page.id.clone()),
                        });
                        continue;
                    };
                    let styles: Vec<(String, f64)> =
                        if story.style_runs.is_empty() { vec![index.run_style(None, None)] } else { story.style_runs.iter().map(|run| index.run_style(run.paragraph_style_id.as_deref(), run.character_style_id.as_deref())).collect() };
                    for (family, size) in &styles {
                        if *size < 8.0 {
                            issues.push(PreflightIssue {
                                severity: "warning".into(),
                                code: "text.below_minimum_size".into(),
                                message: preflight_msg(labels.preflight_text_below_minimum_size, &[frame.id()]),
                                object_id: Some(frame.id().into()),
                                page_id: Some(page.id.clone()),
                            });
                        }
                        let known_family = family == "Layout Sans" || index.families.contains(family.as_str());
                        if !known_family {
                            issues.push(PreflightIssue {
                                severity: "error".into(),
                                code: "font.missing".into(),
                                message: preflight_msg(labels.preflight_font_missing, &[family, frame.id()]),
                                object_id: Some(frame.id().into()),
                                page_id: Some(page.id.clone()),
                            });
                        }
                    }
                    if thread_next.is_none() && story.content.len() > 400 {
                        issues.push(PreflightIssue { severity: "error".into(), code: "text.overset".into(), message: preflight_msg(labels.preflight_text_overset, &[frame.id()]), object_id: Some(frame.id().into()), page_id: Some(page.id.clone()) });
                    }
                }
                Frame::Rect { .. } => {}
            }
        }
    }
    if doc.print_target.as_deref() == Some("print") {
        for link in &doc.links {
            if link.color_profile.as_deref() == Some("RGB") {
                issues.push(PreflightIssue { severity: "warning".into(), code: "asset.rgb_in_print".into(), message: preflight_msg(labels.preflight_asset_rgb_in_print, &[&link.id]), object_id: Some(link.id.clone()), page_id: None });
            }
        }
    }
    issues
}
//#endregion 🔖️Preflight

//#region 🔖️Render
fn layout_tree_item(
    id: impl AsRef<str>,
    label: impl Into<Label>,
    description: Option<String>,
    icon_id: Option<String>,
    action: Option<(semio_plugin::ActionId, Option<UiValue>)>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let label = label.into();
    let mut item = match action {
        Some(action) => tree_item_with_action(id, label.as_str(), description.clone(), action)?,
        None => tree_item_desc(id, label.as_str(), description.clone())?,
    };
    if let semio_plugin::Component::TreeItem(props) = &mut item.component {
        if props.description.is_none() {
            props.description = match description {
                Some(value) => Some(UiText::try_from_string(value).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "layout preflight description admission failed"))?),
                None => None,
            };
        }
        props.icon = match icon_id {
            Some(value) => Some(UiText::try_from_string(value).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "layout preflight icon admission failed"))?),
            None => None,
        };
    }
    Ok(item)
}

fn issue_row(issue: &PreflightIssue, window_id: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let issue_value = ui_value_map([
        ("severity", ui_value_text(&issue.severity)?),
        ("code", ui_value_text(&issue.code)?),
        ("message", ui_value_text(&issue.message)?),
        (
            "objectId",
            match &issue.object_id {
                Some(value) => ui_value_text(value)?,
                None => UiValue::Null,
            },
        ),
        (
            "pageId",
            match &issue.page_id {
                Some(value) => ui_value_text(value)?,
                None => UiValue::Null,
            },
        ),
    ])?;
    let action = match window_id {
        Some(id) => Some(layout_action("focusPreflightIssue", Some(ui_value_map([("issue", issue_value), ("windowId", ui_value_text(id)?)])?))?),
        None => None,
    };
    layout_tree_item(
        format!("layout-preflight.{}.{}", issue.code, issue.object_id.clone().unwrap_or_else(|| issue.message.clone())),
        Label::data(issue.message.clone()),
        Some(format!("{} · {}", issue.severity, issue.code)),
        Some(if issue.severity == "error" { "alert-circle" } else { "alert-triangle" }.into()),
        action,
    )
}

pub fn render(doc: &LayoutSnapshot, labels: &LayoutLabels, windows: &TreeWindows<'_>, window_id: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let issues = run_layout_preflight(doc, labels);
    PanelTreeBuilder::new(LAYOUT_PREFLIGHT_ROOT)?
        .window_section_or_placeholder(windows, LAYOUT_PREFLIGHT_ISSUES, Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.preflight.as_str())?), true, &issues, |issue| issue_row(issue, window_id), semio_s_artifact_layout_layout_editor_commands::ui_label(labels.no_issues.as_str())?)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
