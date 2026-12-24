//! 🎯️ World3d tool pick arm: while a tool asks for operands, a click that hits something belongs to the pick, a click on nothing goes on to the drawing plane, and hover outlines what a click would take.

use super::*;
use semio_os_infinite_world_cursors::{plan_world3d_tool_pick, world_tool_pick_mark, world_tool_pick_target, WorldToolPickCursor, WorldToolPickOutcome, WorldToolPickPurpose, WorldToolPress};
use semio_os_infinite_world_model::WorldPointerContact;

impl WorldInteractionAuthority {
    fn answer_tool_intent(&mut self, generation: u64, context: &mut semio_framework_job::StepContext<'_>) -> WorldInteractionAuthorityStep {
        self.queue.retire_front(generation);
        context.consume_fuel(1);
        WorldInteractionAuthorityStep::Complete
    }

    fn begin_tool_pick(&mut self, cursor: WorldToolPickCursor, context: &mut semio_framework_job::StepContext<'_>) -> WorldInteractionAuthorityStep {
        self.active = Some(WorldInteractionActive::ToolPick { cursor });
        context.consume_fuel(1);
        WorldInteractionAuthorityStep::Pending
    }

    /// 🖱️ Offers an intent to the tool pick before any other arm; `None` leaves it to them.
    pub(crate) fn step_tool_pick(&mut self, session_state: &mut WorldSessionState, camera_state: &WorldCameraState, selection_state: &mut WorldSelectionState, scene_state: &mut WorldSceneState, intent: &WorldInteractionIntent, context: &mut semio_framework_job::StepContext<'_>) -> Option<WorldInteractionAuthorityStep> {
        let asks = selection_state.tool_pick.request.is_some();
        match intent.phase {
            WorldInteractionPhase::Cancel => self.tool_press = None,
            WorldInteractionPhase::PointerLeave => {
                self.tool_hover = None;
                if selection_state.tool_pick.hover.take().is_some() {
                    advance_world3d_view_revision(session_state, scene_state);
                }
            }
            WorldInteractionPhase::PointerMove => {
                self.tool_hover = (asks && !intent.down).then_some([intent.x, intent.y]);
                if let Some(press) = self.tool_press.as_mut().filter(|_| intent.down && intent.button == 0) {
                    press.pending &= !press.travelled(intent);
                    if !selection_state.engaged_everywhere() && (!press.finger || intent.shift || intent.ctrl || intent.meta) {
                        return Some(self.answer_tool_intent(intent.generation, context));
                    }
                }
            }
            WorldInteractionPhase::PointerButton if intent.button == 0 && intent.down => {
                self.tool_press = None;
                if !asks || intent.alt || self.tool_passed == Some(intent.generation) {
                    return None;
                }
                let at = [intent.x, intent.y];
                if intent.contact == WorldPointerContact::HeldFinger {
                    self.engagement_press = false;
                    self.tool_press = Some(WorldToolPress { at, epoch: selection_state.tool_pick.epoch, finger: true, pending: false });
                    return Some(self.answer_tool_intent(intent.generation, context));
                }
                let purpose = WorldToolPickPurpose::Press { finger: intent.contact == WorldPointerContact::Finger };
                return WorldToolPickCursor::new(session_state, camera_state, selection_state, purpose, at).map(|cursor| self.begin_tool_pick(cursor, context));
            }
            WorldInteractionPhase::PointerButton if intent.button == 0 => {
                let press = self.tool_press.take()?;
                let lifted = press.pending && press.epoch == selection_state.tool_pick.epoch && !press.travelled(intent);
                let cursor = lifted.then(|| WorldToolPickCursor::new(session_state, camera_state, selection_state, WorldToolPickPurpose::Release, press.at)).flatten();
                return Some(match cursor {
                    Some(cursor) => self.begin_tool_pick(cursor, context),
                    None => self.answer_tool_intent(intent.generation, context),
                });
            }
            _ => {}
        }
        None
    }

    /// 👻️ The hover cursor a rested pointer owes, once every queued intent is answered.
    pub(crate) fn owed_tool_hover(&mut self, session_state: &WorldSessionState, camera_state: &WorldCameraState, selection_state: &WorldSelectionState) -> Option<WorldToolPickCursor> {
        self.tool_hover.take().and_then(|at| WorldToolPickCursor::new(session_state, camera_state, selection_state, WorldToolPickPurpose::Hover, at))
    }

    /// 👣️ Steps a tool pick. A newer intent interrupts a hover, and a scene that moved on restarts the pick, so no click is lost.
    pub(crate) fn step_tool_pick_cursor(&mut self, mut cursor: WorldToolPickCursor, session_state: &mut WorldSessionState, selection_state: &mut WorldSelectionState, interaction_state: &WorldInteractionState, scene_state: &mut WorldSceneState, generation: u64, context: &mut semio_framework_job::StepContext<'_>) -> WorldInteractionAuthorityStep {
        if cursor.purpose == WorldToolPickPurpose::Hover && self.queue.len > 0 {
            self.tool_hover = Some(cursor.at);
            context.consume_fuel(1);
            return WorldInteractionAuthorityStep::Pending;
        }
        match cursor.step(session_state, selection_state, interaction_state, scene_state, context) {
            WorldInteractionStep::Pending => {
                self.active = Some(WorldInteractionActive::ToolPick { cursor });
                WorldInteractionAuthorityStep::Pending
            }
            WorldInteractionStep::Stale => {
                match cursor.purpose {
                    WorldToolPickPurpose::Hover => self.tool_hover = Some(cursor.at),
                    WorldToolPickPurpose::Release => self.tool_press = Some(WorldToolPress { at: cursor.at, epoch: selection_state.tool_pick.epoch, finger: true, pending: true }),
                    WorldToolPickPurpose::Press { .. } => {}
                }
                context.consume_fuel(1);
                WorldInteractionAuthorityStep::Pending
            }
            WorldInteractionStep::Fault => {
                self.faulted = true;
                WorldInteractionAuthorityStep::Fault
            }
            WorldInteractionStep::Complete => {
                let outcome = cursor.outcome(interaction_state, scene_state);
                match cursor.purpose {
                    WorldToolPickPurpose::Hover => {
                        let mark = if let WorldToolPickOutcome::Pick(hit) = &outcome { world_tool_pick_mark(interaction_state, hit) } else { None };
                        if selection_state.tool_pick.hover != mark {
                            selection_state.tool_pick.hover = mark;
                            advance_world3d_view_revision(session_state, scene_state);
                        }
                        context.consume_fuel(1);
                        WorldInteractionAuthorityStep::Complete
                    }
                    WorldToolPickPurpose::Press { .. } if matches!(outcome, WorldToolPickOutcome::Nothing) => {
                        self.tool_passed = Some(generation);
                        context.consume_fuel(1);
                        WorldInteractionAuthorityStep::Pending
                    }
                    WorldToolPickPurpose::Press { finger } => {
                        self.engagement_press = false;
                        self.tool_press = Some(WorldToolPress { at: cursor.at, epoch: selection_state.tool_pick.epoch, finger, pending: finger });
                        if finger { self.answer_tool_intent(generation, context) } else { self.take_tool_pick(outcome, session_state, selection_state, interaction_state, scene_state, generation, context) }
                    }
                    WorldToolPickPurpose::Release => self.take_tool_pick(outcome, session_state, selection_state, interaction_state, scene_state, generation, context),
                }
            }
        }
    }

    fn take_tool_pick(&mut self, outcome: WorldToolPickOutcome, session_state: &mut WorldSessionState, selection_state: &mut WorldSelectionState, interaction_state: &WorldInteractionState, scene_state: &mut WorldSceneState, generation: u64, context: &mut semio_framework_job::StepContext<'_>) -> WorldInteractionAuthorityStep {
        let (refusal, taken) = match outcome {
            WorldToolPickOutcome::Nothing => return self.answer_tool_intent(generation, context),
            WorldToolPickOutcome::Refused(kind) => (Some(kind), None),
            WorldToolPickOutcome::Pick(hit) => (None, world_tool_pick_target(interaction_state, scene_state, &hit).map(|target| (target, hit))),
        };
        if selection_state.tool_pick.refusal != refusal {
            selection_state.tool_pick.refusal = refusal;
            advance_world3d_view_revision(session_state, scene_state);
        }
        match taken.and_then(|(target, hit)| plan_world3d_tool_pick(session_state, generation, &target, hit.element, hit.point)) {
            Some(plan) => {
                self.active = Some(WorldInteractionActive::Plan { plan, retirement: None });
                context.consume_fuel(1);
                WorldInteractionAuthorityStep::Pending
            }
            None => self.answer_tool_intent(generation, context),
        }
    }
}
