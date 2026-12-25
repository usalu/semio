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
use semio_s_artifact_layout_layout_editor_commands::{cards, layout_action, ui_value_map, ui_value_text};
use semio_s_artifact_layout_layout_engine::scene::cards as scene_cards;
use semio_s_artifact_layout_layout_engine::text_fit::{text_fit, uncovered_text, OversetFrame, TextFit};
use scene_cards::host::{self as cards_host, contract::{CardProgress, CardSeverity}, CardStatus};
use scene_cards::{CardLinks, DisplayCard};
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

fn frame_issue(severity: &str, code: &str, message: String, frame_id: &str, page_id: &str) -> PreflightIssue {
    PreflightIssue { severity: severity.into(), code: code.into(), message, object_id: Some(frame_id.into()), page_id: Some(page_id.into()) }
}

fn document_issue(severity: &str, code: &str, message: String) -> PreflightIssue {
    PreflightIssue { severity: severity.into(), code: code.into(), message, object_id: None, page_id: None }
}

fn link_issues(issues: &mut Vec<PreflightIssue>, link: Option<&semio_s_artifact_layout_layout_model::ImageLink>, frame_id: &str, page_id: &str, labels: &LayoutLabels) {
    let (severity, code, template) = match link.map(resolve_link_state) {
        Some("missing") | None => ("error", "asset.missing", labels.preflight_asset_missing),
        Some("modified") => ("warning", "asset.modified", labels.preflight_asset_modified),
        Some("low_resolution") => ("warning", "asset.low_resolution", labels.preflight_asset_low_resolution),
        _ => return,
    };
    issues.push(frame_issue(severity, code, preflight_msg(template, &[frame_id]), frame_id, page_id));
}

/// 🎟️ Card job turns one preflight run spends; unfinished cards are listed as being checked and the panel is rendered again.
const CARD_PREFLIGHT_TURNS: usize = 16;

/// 🧾️ What the card's own job finds, running it a bounded number of turns when no surface has finished it yet.
fn job_issues(issues: &mut Vec<PreflightIssue>, links: &CardLinks<'_>, frame: &Frame, page_id: &str, labels: &LayoutLabels, turns: &mut usize) {
    let Frame::Card { id, bounds, card_kind, content, link_id, .. } = frame else { return };
    let card = DisplayCard::linked(links, id, bounds, card_kind, content, link_id.as_deref());
    let findings = || cards_host::shared(|host| host.findings(&card.kind, &card.content, card.asset_hash, [bounds.width, bounds.height]));
    let mut found = findings();
    let mut progress = Default::default();
    while found.is_none() && *turns > 0 {
        *turns -= 1;
        progress = match scene_cards::advance(&card).status {
            CardStatus::Stale(progress) | CardStatus::Partial(progress) | CardStatus::Pending(progress) => progress,
            CardStatus::Ready | CardStatus::Refused => progress,
        };
        found = findings();
    }
    let german = labels.language.as_str() == "de";
    let mut push = |severity: &str, code: &str, finding: &str| issues.push(frame_issue(severity, code, preflight_msg(labels.preflight_card_issue, &[id, finding]), id, page_id));
    let Some(found) = found else {
        scene_cards::request_refresh();
        let CardProgress { done, total } = progress;
        let finding = if german { format!("Wird noch geprüft ({done} von {total})") } else { format!("Still being checked ({done} of {total})") };
        return push("info", "card.checking", &finding);
    };
    let sharp = link_id.as_deref().is_some_and(|id| links.original_prints_sharp(id, [bounds.width, bounds.height]));
    for issue in found.iter().filter(|issue| !(sharp && issue.code == "image-low-resolution")) {
        push(if issue.severity == CardSeverity::Error { "error" } else { "warning" }, issue.code, if german { &issue.de } else { &issue.en });
    }
}

/// 🔎️ The first field of a card's content its descriptor refuses, or the whole text when it is no record.
fn invalid_field(descriptor: &cards::CardDescriptor, content: &str) -> Option<String> {
    use semio_s_artifact_layout_layout_editor_commands::cards::CardContentError;
    match cards::CardContent::parse(content).and_then(|record| record.validate(descriptor)) {
        Ok(()) => None,
        Err(CardContentError::UnknownField { key } | CardContentError::InvalidField { key } | CardContentError::DuplicateKey { key }) => Some(key),
        Err(CardContentError::Syntax { .. }) => Some(content.chars().take(24).collect()),
    }
}

/// 🚦️ Runs every preflight check over the document, returning the flat issue list — shared by this
/// panel's tree and the export package's zip manifest.
pub fn run_layout_preflight(doc: &LayoutSnapshot, labels: &LayoutLabels) -> Vec<PreflightIssue> {
    let index = PreflightIndex::new(doc);
    let links = CardLinks::new(doc);
    let mut turns = CARD_PREFLIGHT_TURNS;
    let mut issues = Vec::new();
    let (overset, text_state) = match text_fit(doc) {
        TextFit::Checked(frames) => (frames, None),
        TextFit::Checking { done, total } => {
            scene_cards::request_refresh();
            (Vec::new(), Some(document_issue("info", "text.checking", preflight_msg(labels.preflight_text_checking, &[&done.to_string(), &total.to_string()]))))
        }
        TextFit::Failed(reason) => (Vec::new(), Some(document_issue("warning", "text.unchecked", preflight_msg(labels.preflight_text_unchecked, &[&reason])))),
    };
    scene_cards::begin_pass();
    for (page_index, page) in doc.pages.iter().enumerate() {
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
                    link_issues(&mut issues, link, frame.id(), &page.id, labels);
                    if link.is_some_and(|entry| entry.proxy_data_url.is_none()) && bounds.width > 0.0 && bounds.height > 0.0 {
                        issues.push(frame_issue("info", "image.empty_frame", preflight_msg(labels.preflight_image_empty_frame, &[frame.id()]), frame.id(), &page.id));
                    }
                }
                Frame::Card { card_kind, content, link_id, .. } => {
                    let link = link_id.as_deref().and_then(|id| index.links.get(id).copied());
                    let Some(card) = cards::entry(card_kind) else {
                        issues.push(frame_issue("error", "card.unknown_kind", preflight_msg(labels.preflight_card_kind_unknown, &[frame.id(), card_kind]), frame.id(), &page.id));
                        continue;
                    };
                    let reported = issues.len();
                    if let Some(key) = invalid_field(card.descriptor, content) {
                        issues.push(frame_issue("error", "card.invalid_field", preflight_msg(labels.preflight_card_field_invalid, &[frame.id(), &key]), frame.id(), &page.id));
                    }
                    if !card.descriptor.media.is_empty() {
                        link_issues(&mut issues, link, frame.id(), &page.id, labels);
                    }
                    if issues[reported..].iter().all(|issue| issue.severity != "error") {
                        job_issues(&mut issues, &links, frame, &page.id, labels, &mut turns);
                    }
                }
                Frame::Text { story_id, .. } => {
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
                    if overset.iter().any(|found: &OversetFrame| found.page_index == page_index && found.frame_id == frame.id()) {
                        issues.push(frame_issue("error", "text.overset", preflight_msg(labels.preflight_text_overset, &[frame.id()]), frame.id(), &page.id));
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
    for finding in uncovered_text(doc) {
        if let Some(page) = doc.pages.get(finding.page_index) {
            issues.push(frame_issue("warning", "text.no_font", preflight_msg(labels.preflight_text_no_font, &[&finding.characters]), &finding.frame_id, &page.id));
        }
    }
    issues.extend(text_state);
    let mut seen = std::collections::HashSet::new();
    issues.retain(|issue| seen.insert((issue.severity.clone(), issue.code.clone(), issue.message.clone(), issue.object_id.clone(), issue.page_id.clone())));
    issues
}

/// 🔑️ Each issue with its row key, in list order: code, object and page, numbered where one frame has several findings of one code. The panel rows and their context menu share it.
pub fn preflight_rows(issues: Vec<PreflightIssue>) -> Vec<(String, PreflightIssue)> {
    let mut taken = std::collections::HashMap::<String, usize>::new();
    issues
        .into_iter()
        .map(|issue| {
            let mut key = format!("{LAYOUT_PREFLIGHT_ROOT}.{}", issue.code);
            for part in [&issue.object_id, &issue.page_id].into_iter().flatten() {
                key.push('.');
                key.push_str(part);
            }
            let earlier = taken.entry(key.clone()).or_default();
            if *earlier > 0 {
                key = format!("{key}#{earlier}");
            }
            *earlier += 1;
            (key, issue)
        })
        .collect()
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

fn issue_row(key: &str, issue: &PreflightIssue, window_id: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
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
        key,
        Label::data(issue.message.clone()),
        Some(format!("{} · {}", issue.severity, issue.code)),
        Some(if issue.severity == "error" { "alert-circle" } else { "alert-triangle" }.into()),
        action,
    )
}

pub fn render(doc: &LayoutSnapshot, labels: &LayoutLabels, windows: &TreeWindows<'_>, window_id: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let rows = preflight_rows(run_layout_preflight(doc, labels));
    PanelTreeBuilder::new(LAYOUT_PREFLIGHT_ROOT)?
        .window_section_or_placeholder(windows, LAYOUT_PREFLIGHT_ISSUES, Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.preflight.as_str())?), true, &rows, |(key, issue)| issue_row(key, issue, window_id), semio_s_artifact_layout_layout_editor_commands::ui_label(labels.no_issues.as_str())?)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
