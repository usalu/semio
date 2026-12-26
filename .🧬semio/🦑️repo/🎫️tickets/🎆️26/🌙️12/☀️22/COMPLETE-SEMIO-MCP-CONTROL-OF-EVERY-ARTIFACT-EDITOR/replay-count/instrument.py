"""🔬️ Measurement only (never in a release tree): the replay initializer names the stage of its next unit.
python3 instrument.py --root <tree>"""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1]).resolve()
assert root.name != "final-src", "measurement only"
replay = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay"


def add(path, anchor, addition):
    text = path.read_text()
    if "unit_stage" not in text:
        assert text.count(anchor) == 1, (str(path), anchor)
        path.write_text(text.replace(anchor, addition + anchor))


add(replay / "🧬️native/🦀️.rs", "    pub fn take_failure(&mut self)",
    "    pub fn unit_stage(&self)->String{\n"
    "        if self.phase>=4{return if self.owner.is_some(){\"finish.producer-close\"}else if self.input.occupied(){\"finish.input-close\"}else if self.next_close.is_some(){\"finish.base-close\"}else if self.replacement_key.is_some(){\"finish.replacement-close\"}else if self.history.is_some(){\"finish.history-close\"}else if self.next.is_some(){\"finish.adopt-next\"}else if self.issuer.is_some()||self.issuer_close.is_some(){\"finish.issuer-close\"}else{\"finish.rest\"}.into()}\n"
    "        if let Some(owner)=self.owner.as_ref(){return if owner.is_finished(){\"producer.result\".into()}else{format!(\"producer.step{}\",if owner.task.is_some(){\"\"}else{\".settle\"})}}\n"
    "        if self.issuer.is_none(){\"issuer\"}else if self.history.is_none(){\"history-admit\"}else if !self.input.is_some(){\"projection\"}else{\"producer.begin\"}.into()\n"
    "    }\n")
add(replay / "🦀️.rs", "    fn running(&self) -> bool {",
    "    pub fn unit_stage(&self)->String{\n"
    "        if self.runtime.as_ref().is_some_and(|runtime|runtime.close_active.is_some()){return format!(\"settle.after-{}\",self.stage_name())}\n"
    "        match self.phase{\n"
    "            Phase::Fold{..} if self.native.active()=>format!(\"fold.{}\",self.native.unit_stage()),\n"
    "            Phase::CommitApplied{..}|Phase::CommitRedo{..}=>format!(\"commit.{}\",if self.commit_ready{\"finish\"}else if self.digest.digest().is_none(){\"edit-digest\"}else if self.effective_digest.digest().is_none(){\"effective-digest\"}else{\"metadata\"}),\n"
    "            _=>self.stage_name(),\n"
    "        }\n"
    "    }\n"
    "    fn stage_name(&self)->String{let name=format!(\"{:?}\",self.phase);name.split([' ','{','(']).next().unwrap_or_default().to_string()}\n\n")
print("instrumented")
