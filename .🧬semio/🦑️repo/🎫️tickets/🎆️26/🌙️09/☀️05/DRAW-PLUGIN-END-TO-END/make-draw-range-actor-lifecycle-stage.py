"""♻️ Register paid actor-owned selection retirement on the existing instance lifecycle."""
from hashlib import sha256
import json
from pathlib import Path

owner=Path(".cache/drcr/range.rs")
owner_base=owner.read_bytes()
pinned=json.loads(Path(".cache/drcr/manifest.json").read_bytes())["owner"]
assert sha256(owner_base).hexdigest()==pinned
text=owner_base.decode()
anchor="    pub fn terminal_is_empty(&self) -> bool"
assert text.count(anchor)==1
text=text.replace(anchor,'''    /// ♻️ Requests actor retirement only after the original candidate was revoked or handed to Store.
    pub fn retirement_requested(&self) -> bool { self.pending.as_ref().is_some_and(|pending| pending.closing) }

    /// 📏️ Quotes the scheduler transition before granting the exact owned retirement.
    pub fn actor_close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.pending.as_ref().is_some_and(|pending| !pending.closing_by_actor) {
            return Ok(RetirementDemand { copy_bytes: 2 * std::mem::size_of::<bool>(), depth: 1, ..Default::default() });
        }
        self.close_demands(body)
    }

    /// 🛑️ On each paid maintenance or shutdown turn, advance the same already owned candidate.
    pub fn actor_close_one(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.pending.as_ref().is_some_and(|pending| !pending.closing_by_actor) {
            let before = cx.retained_progress();
            if !self.begin_close(cx)? { return Ok(InteractiveJobCloseStep::Blocked); }
            let progress = semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        self.close_step(cx)
    }

'''+anchor)
out=Path(".cache/drcl")
out.mkdir(parents=True,exist_ok=True)
with (out/"range.rs").open("w") as f:
    f.write(text)
app=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs")
base=app.read_bytes()
body=base.decode()
updates=[
('        if let Some(source) = self.media.natural_source.as_ref().filter(|_| self.natural_source_can_close()) {','''        if !self.interaction.tree_range_owner.terminal_is_empty() {
            return self.interaction.tree_range_owner.actor_close_demands(body);
        }
        if let Some(source) = self.media.natural_source.as_ref().filter(|_| self.natural_source_can_close()) {'''),
('        self.ladder_ref().maintenance_ladder_demands(body,maximum_work_units)','''        if self.interaction.tree_range_owner.retirement_requested() {
            return self.interaction.tree_range_owner.actor_close_demands(body);
        }
        self.ladder_ref().maintenance_ladder_demands(body,maximum_work_units)'''),
('        if self.media.natural_source.is_some() && self.natural_source_can_close()','''        if !self.interaction.tree_range_owner.terminal_is_empty() && self.constructor.constructor_terminal_is_empty()
            && self.original_controller_close.as_ref().is_none_or(|owner| (owner.terminal)(&self.app))
        {
            let demand = self.interaction.tree_range_owner.actor_close_demands(loan.maximum_copy_bytes)?;
            return original_lifecycle_step(cx, loan, demand, |same, _| {
                let before = same.retained_progress();
                self.interaction.tree_range_owner.actor_close_one(same)?;
                let progress = original_lifecycle_delta(before, same.retained_progress())?;
                Ok((PluginLifecycleStep::Progress(progress), false))
            });
        }
        if self.media.natural_source.is_some() && self.natural_source_can_close()'''),
('    fn close_terminal_is_empty(&self) -> bool { self.lifecycle_ref().close_terminal_is_empty() }','    fn close_terminal_is_empty(&self) -> bool { self.interaction.tree_range_owner.terminal_is_empty() && self.lifecycle_ref().close_terminal_is_empty() }'),
('        self.lifecycle_ctx().maintenance_ladder_step(cx,loan)','''        if self.interaction.tree_range_owner.retirement_requested() {
            let demand = self.interaction.tree_range_owner.actor_close_demands(loan.maximum_copy_bytes)?;
            return original_lifecycle_step(cx, loan, demand, |same, _| {
                let before = same.retained_progress();
                self.interaction.tree_range_owner.actor_close_one(same)?;
                let progress = original_lifecycle_delta(before, same.retained_progress())?;
                Ok((PluginLifecycleStep::Progress(progress), false))
            });
        }
        self.lifecycle_ctx().maintenance_ladder_step(cx,loan)'''),
]
for before,after in updates:
    assert body.count(before)==1,before
    body=body.replace(before,after)
point="            || self.interaction.local_interaction_query.as_ref().is_some_and(|query| query.has_pending_work())"
assert body.count(point)==2
body=body.replace(point,point+"\n            || self.interaction.tree_range_owner.retirement_requested()")
assert app.read_bytes()==base
with (out/"plugin-app.rs").open("w") as f:
    f.write(body)
with (out/"manifest.json").open("w") as f:
    json.dump(dict(ownerBase=pinned,owner=sha256(text.encode()).hexdigest(),app=str(app),appBase=sha256(base).hexdigest(),appOutput=sha256(body.encode()).hexdigest()),f,ensure_ascii=False,indent=2)
