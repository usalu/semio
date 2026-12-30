//! 🎹️ View steps: the stepping shortcuts (next and previous check, governing check, combination) as events of the ephemeral local view lane. A key becomes `viewportAct`, the action becomes a step intent, and the intent resolves against the settled report and the scene into `ViewCheck` / `ViewTrack` / `ViewSeek` / `ViewItem` events; the document is never touched.
//!
//! 🔗️ Keys: [`shortcuts`](crate::accessibility::focus_order::shortcuts); walking order: [`step_index`](crate::accessibility::focus_order::step_index), [`step_governing`](crate::accessibility::focus_order::step_governing); see `visual-editor-architecture.md` §8.2.

use crate::*;
use crate::accessibility::focus_order::{shortcut_action_id, step_governing, step_index, ShortcutAction};
use semio_s_plugin_norm_structural_scene::{StructuralScene, TrackKind};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

fn list_order(report: &CheckReport) -> Vec<usize> {
    plan_checks(report, &ChecksViewState::default(), Locale::En).into_iter().flat_map(|group| group.rows).collect()
}

/// 🔢️ The events one step intent makes: `Check` walks the checks in the order of the default checks list (worst entity first), `Governing` from the governing check down (verdict severity, then utilisation; not applicable last), both wrapping and starting from the check the view selected; `Combination` selects the next keyframe of the scene's combination track (track, value and index), nothing when the scene has none. The scene is only projected for a combination step.
pub fn resolve_view_step(step: ViewStep, forward: bool, report: &CheckReport, scene: impl FnOnce() -> StructuralScene, view: &ViewLane) -> Vec<LaneEvent> {
    let current = view.check.map(|index| index as usize);
    let check = |index: Option<usize>| index.map(|index| vec![LaneEvent::ViewCheck(Some(index as u32))]).unwrap_or_default();
    match step {
        ViewStep::Check => {
            let order = list_order(report);
            let at = current.and_then(|check| order.iter().position(|index| *index == check));
            check(step_index(order.len(), at, forward).map(|position| order[position]))
        }
        ViewStep::Governing => {
            let verdicts: Vec<Option<(u8, f64)>> = report.checks.iter().map(|check| (check.status != CheckStatus::NotApplicable).then_some((check.status.severity(), check.utilization))).collect();
            check(step_governing(&verdicts, current, forward))
        }
        ViewStep::Combination => {
            let scene = scene();
            let Some(track) = scene.tracks.iter().find(|track| matches!(track.kind, TrackKind::Combination)) else { return Vec::new() };
            step_index(track.keyframes.len(), view.item.map(|item| item as usize), forward)
                .map(|item| vec![LaneEvent::ViewTrack(Some(track.id.clone())), LaneEvent::ViewSeek(track.keyframes[item].at), LaneEvent::ViewItem(Some(item as u32))])
                .unwrap_or_default()
        }
        ViewStep::Track => {
            let scene = scene();
            let Some(track) = view.track.as_deref().and_then(|id| scene.tracks.iter().find(|track| track.id == id)) else { return Vec::new() };
            let at = view.value.unwrap_or(track.min) + if forward { track.step } else { -track.step };
            vec![LaneEvent::ViewSeek(at.clamp(track.min, track.max))]
        }
    }
}

/// 🏋️ The events that show one load case: the combination keyframe whose position (counted from 0) or caption in either language is `load_case`, selected on its track; nothing when the model has no such case.
pub fn resolve_load_case(load_case: &str, scene: &StructuralScene) -> Vec<LaneEvent> {
    let Some(track) = scene.tracks.iter().find(|track| matches!(track.kind, TrackKind::Combination)) else { return Vec::new() };
    let named = |item: &usize| *item == load_case.parse::<usize>().unwrap_or(usize::MAX) || track.keyframes[*item].caption.en == load_case || track.keyframes[*item].caption.de == load_case;
    (0..track.keyframes.len())
        .find(named)
        .map(|item| vec![LaneEvent::ViewTrack(Some(track.id.clone())), LaneEvent::ViewSeek(track.keyframes[item].at), LaneEvent::ViewItem(Some(item as u32))])
        .unwrap_or_default()
}

/// 🚫️ A view event that names a layer or load case the scene does not have: the notice code of the refusal, the name that was asked for and the values the scene accepts, written the same in both languages.
#[derive(Clone, Debug, PartialEq)]
pub struct UnknownViewTarget {
    pub code: &'static str,
    pub value: String,
    pub valid: String,
}

impl UnknownViewTarget {
    /// 🗣️ The English and German sentence of the refusal.
    pub fn message(&self) -> String {
        let (value, valid) = (&self.value, if self.valid.is_empty() { "-" } else { &self.valid });
        let (en, de) = if self.code == VIEW_FAULT_UNKNOWN_LAYER { ("layer", "Unbekannte Ebene") } else { ("load case", "Unbekannter Lastfall") };
        format!("unknown {en} '{value}'; valid: {valid} / {de} „{value}“; gültig: {valid}")
    }
}

/// 🔖️ The notice code of an unknown layer id.
pub const VIEW_FAULT_UNKNOWN_LAYER: &str = "norm.view.unknown-layer";
/// 🔖️ The notice code of an unknown load case.
pub const VIEW_FAULT_UNKNOWN_LOAD_CASE: &str = "norm.view.unknown-load-case";

/// 🔍️ The refusal of `event` when it names a layer or load case that `scene` lacks; none for every known target and every other event. The scene is only projected for a layer or load case.
pub fn unknown_view_target(event: &LaneEvent, scene: impl FnOnce() -> StructuralScene) -> Option<UnknownViewTarget> {
    match event {
        LaneEvent::ViewLayer(layer) => {
            let scene = scene();
            (!scene.layers.iter().any(|known| known.id == *layer)).then(|| UnknownViewTarget { code: VIEW_FAULT_UNKNOWN_LAYER, value: layer.clone(), valid: scene.layers.iter().map(|known| known.id.as_str()).collect::<Vec<_>>().join(", ") })
        }
        LaneEvent::ViewLoadCase(load_case) => {
            let scene = scene();
            resolve_load_case(load_case, &scene).is_empty().then(|| {
                let cases = scene.tracks.iter().find(|track| matches!(track.kind, TrackKind::Combination)).map(|track| track.keyframes.as_slice()).unwrap_or_default();
                let named = cases.iter().enumerate().map(|(item, case)| if case.caption.en == case.caption.de { format!("{item} ({})", case.caption.en) } else { format!("{item} ({} / {})", case.caption.en, case.caption.de) });
                UnknownViewTarget { code: VIEW_FAULT_UNKNOWN_LOAD_CASE, value: load_case.clone(), valid: named.collect::<Vec<_>>().join(", ") }
            })
        }
        _ => None,
    }
}

/// 🧮️ Whether `event` needs the report or the scene to become lane state.
pub fn needs_resolution(event: &LaneEvent) -> bool {
    matches!(event, LaneEvent::ViewStep { .. } | LaneEvent::ViewLoadCase(_))
}

/// 🎹️ Replaces every step intent of `events` by its resolved events, keeps all other events.
pub fn resolve_view_steps(events: Vec<LaneEvent>, report: &CheckReport, scene: impl Fn() -> StructuralScene, view: &ViewLane) -> Vec<LaneEvent> {
    events
        .into_iter()
        .flat_map(|event| match event {
            LaneEvent::ViewStep { step, forward } => resolve_view_step(step, forward, report, &scene, view),
            LaneEvent::ViewLoadCase(load_case) => resolve_load_case(&load_case, &scene()),
            other => vec![other],
        })
        .collect()
}

/// 👁️ The read-only step of a viewer: the next [`ViewLane`] after one stepping intent, folded from the resolved events exactly like the editor transient does. It reads the report and the scene only and returns a view lane, so a viewer that keeps this lane in its host view state steps checks and combinations without any document, config or draft mutation.
pub fn step_view(view: &ViewLane, step: ViewStep, forward: bool, report: &CheckReport, scene: impl FnOnce() -> StructuralScene) -> ViewLane {
    resolve_view_step(step, forward, report, scene, view).into_iter().fold(NormTransient::default().with_view(view.clone()), NormTransient::apply).view
}
