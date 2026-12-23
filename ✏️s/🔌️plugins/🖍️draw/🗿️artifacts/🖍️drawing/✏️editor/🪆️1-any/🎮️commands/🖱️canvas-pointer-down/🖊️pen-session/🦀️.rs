//! 🖊️ What the drawing session does with the pen: a press, the hover over a selected path and the draft's marker.

use super::*;

impl DrawingSession {
    /// 🖱️ One pen press; the first press of a draft may continue a selected open path.
    pub(super) fn press_pen(&mut self, pointer: DrawingPointer, raw: [f64; 2]) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        let tolerance = self.tolerance();
        let drafting = (self.tool.matches("drafting") || self.tool.matches("pulling")) && self.tool.context().utility == "pen";
        self.pen_hint = None;
        if !drafting {
            self.refresh_pen_lookup(PEN_LOOKUP_PRESS);
        }
        let lookup = self.pen_lookup.as_ref().filter(|_| !drafting);
        let continuation = lookup.filter(|_| !pointer.alt).and_then(|lookup| pen_continuation(lookup, raw, tolerance));
        let edit = lookup.filter(|_| continuation.is_none()).zip(self.base.as_ref()).and_then(|(lookup, base)| pen_selection_edit(lookup, &base.document, raw, tolerance, pointer.alt));
        if let Some(edit) = edit {
            return self.step(canvas_tool::Event::Once(edit));
        }
        self.step(canvas_tool::Event::PenDown(DrawingPenPress { pointer, raw, tolerance, continuation }))
    }

    fn refresh_pen_lookup(&mut self, budget: usize) {
        let Some(base) = self.base.as_ref().filter(|_| !self.interaction.ids.is_empty()) else {
            self.pen_lookup = None;
            return;
        };
        let key = if self.source_identity.is_some() { 0 } else { std::ptr::from_ref::<DrawingSnapshot>(&base.document) as usize };
        let mut lookup = self.pen_lookup.take().filter(|lookup| lookup.ids == self.interaction.ids && lookup.document == key).unwrap_or_else(|| DrawingPenLookup::new(&base.document, &self.interaction.ids, key));
        lookup.advance(&base.document, budget);
        self.pen_lookup = (!lookup.sources.is_empty()).then_some(lookup);
    }

    /// 🔒️ Whether the session holds pen hover state that the next pointer move reuses.
    pub fn pen_hovering(&self) -> bool {
        self.pen_lookup.is_some() || self.pen_hint.is_some()
    }

    /// 👆️ A pen hover without a draft: remembers what a press here would do to a selected path; whether it would.
    pub fn hover_pen(&mut self, world: [f64; 2], alt: bool) -> bool {
        let tolerance = self.tolerance();
        self.refresh_pen_lookup(PEN_LOOKUP_SLICE);
        let hint = self.pen_lookup.as_ref().and_then(|lookup| selected_pen_target(lookup, world, tolerance, alt)).map(|(_, _, hint)| hint);
        if hint != self.pen_hint {
            self.pen_hint = hint;
            self.preview_seq = self.preview_seq.wrapping_add(1);
        }
        hint.is_some()
    }

    /// 💡️ The pen marker to paint: closing while a draft points at its closing anchor, else the hovered path edit.
    pub(super) fn visible_pen_hint(&self) -> Option<DrawingPenHint> {
        let context = self.tool.context();
        if !self.drafting() {
            return self.pen_hint.filter(|_| self.tool.at_rest());
        }
        let target = match &context.pen.continuation {
            Some(continuation) => continuation.other,
            None if context.points.len() > 1 => context.points[0],
            None => return None,
        };
        let closing = if self.tool.matches("pulling") { context.pen.closing } else { distance(context.cursor, target) <= self.tolerance() };
        (context.utility == "pen" && closing).then_some(DrawingPenHint { kind: DrawingPenHintKind::Close, at: target })
    }

    /// ✏️ Whether a pen or polygon draft is open.
    pub fn drafting(&self) -> bool {
        self.tool.matches("drafting") || self.tool.matches("pulling")
    }

    /// 🔙️ Backspace: the open draft loses its last anchor.
    pub fn remove_draft_anchor(&mut self) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        self.step(canvas_tool::Event::RemoveAnchor)
    }
}
