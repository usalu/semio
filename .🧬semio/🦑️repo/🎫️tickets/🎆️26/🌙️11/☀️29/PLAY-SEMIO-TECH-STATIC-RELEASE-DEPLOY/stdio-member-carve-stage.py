#!/usr/bin/env python3
import re, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
STAGE = Path(__file__).resolve().parent / "🗑️generated" / "m"
REL = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs"

HELPERS = '''/// 🪸️ Names the member-open stage of one persisted hydration phase; one non-generic copy serves every member crate.
fn hydration_stage(active:bool,phase:semio_os_store_document::persisted_document_hydration::Phase)->&'static str{
    use semio_os_store_document::persisted_document_hydration::Phase as Hydration;
    if active{return "member-open.history.retire-active"}
    match phase{
@ARMS@
    }
}

/// 🪮️ Checks one open's replacement identity, cancellation and expiry without knowing its member types.
fn check_open_authority(replacement:Option<semio_framework_job::ReplacementIdentity>,expires_at_us:u64,cx:&StepContext<'_>)->Result<(),MemberOpenDiagnostic>{
    if cx.replacement_is_stale(replacement){return Err(MemberOpenDiagnostic::Stale)}
    if cx.is_cancelled(){return Err(MemberOpenDiagnostic::Cancelled)}
    if cx.now_us().is_none_or(|now|now>=expires_at_us){return Err(MemberOpenDiagnostic::Expired)}
    Ok(())
}

/// 🛼️ Replay progress over the decoded history, or one unit before it exists.
fn open_replay_progress(decoded:Option<&semio_os_spr::HistoryLog>)->MemberOpenProgress{
    let total=decoded.map_or(1,|history|history.edits.len()+history.transitions.len()+history.conflicts.len()+1);
    MemberOpenProgress{phase:MemberOpenPhase::Replay,completed:0,total:total as u64}
}

/// 🫎️ Folds every declared history limit of a member roster into the widest verification envelope.
fn history_limits_envelope(declarations:&[MemberOpenDeclaration])->Result<RetainedSprLimits,MemberOpenDiagnostic>{
    if declarations.is_empty(){return Err(MemberOpenDiagnostic::Identity)}
    declarations.iter().try_fold(RetainedSprLimits{file_bytes:0,frame_body_bytes:0,records:0},|envelope,declaration|{let original=declaration.history_limits;original.validate().map_err(|_|MemberOpenDiagnostic::Capacity)?;Ok(RetainedSprLimits{file_bytes:envelope.file_bytes.max(u64::from(original.file_bytes)),frame_body_bytes:envelope.frame_body_bytes.max(u64::from(original.frame_body_bytes)),records:envelope.records.max(u64::from(original.records))})})
}

/// 🪠️ Advances the retirement of an active owner by one bounded step; true while it still owns the turn.
fn drive_active_retirement(active:&mut Option<Box<dyn ErasedSnapshotRetirement>>,cx:&mut StepContext<'_>,grant:RetainedCloneGrant)->Result<bool,MemberOpenDiagnostic>{
    if active.is_none(){return Ok(false)}
    if cx.should_yield(){return Ok(true)}
    let child=RetainedCloneGrant{maximum_items:grant.maximum_items.min(1),..grant};
    let Some((step,performed))=with_close_effect(cx,child,|_,effect|semio_os_store_read::settle_close_poll(semio_os_store_read::artifact_retirement_box_close_step(active,effect.grant().maximum_copy_bytes,effect))).map_err(|_|MemberOpenDiagnostic::Initialization)? else{return Ok(true)};
    let step=step.map_err(|_|MemberOpenDiagnostic::Initialization)?;
    let progress=match step{RetainedCloneStep::Progress(progress)|RetainedCloneStep::Complete(progress)=>progress};
    semio_framework_os_store_member_open::record_member_step_performed(cx,progress,performed)?;
    Ok(true)
}

enum GenesisCapture{Pending(MemberOpenProgress),Rejected(MemberOpenDiagnostic),Complete}

/// 🛖️ Borrows the retained fields one genesis capture step reads and writes.
struct GenesisFields<'a>{pack:&'a mut Option<Vec<u8>>,hasher:&'a mut semio_framework_hash::Hasher,page:&'a mut Option<Box<[u8;semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES]>>,progress:&'a mut RetainedCloneProgress}

/// 🪏️ Copies the admitted snapshot bytes of one open into its genesis pack, one bounded chunk per step; one non-generic copy serves every member crate.
fn capture_genesis(cx:&mut StepContext<'_>,grant:RetainedCloneGrant,request:&mut MemberOpenRequest,fields:GenesisFields<'_>,replay:MemberOpenProgress)->GenesisCapture{
    let GenesisFields{pack,hasher,page,progress}=fields;
    if cx.stage()!="member-open.snapshot.capture-genesis"{cx.set_stage("member-open.snapshot.capture-genesis");}
    let frame=match request.step_input(cx){
        semio_framework_os_store_member_open::MemberOpenInputStep::Framed(frame)=>frame,
        semio_framework_os_store_member_open::MemberOpenInputStep::Pending(progress)=>return GenesisCapture::Pending(progress),
        semio_framework_os_store_member_open::MemberOpenInputStep::Rejected(diagnostic)=>return GenesisCapture::Rejected(diagnostic),
    };
    let total=frame.snapshot_range().1;
    if pack.is_none(){
        match admit_member_input_buffer(pack,total,grant){
            Ok(Some(admitted))=>{*progress=admitted;if let Err(diagnostic)=semio_framework_os_store_member_open::record_member_step(cx,admitted){return GenesisCapture::Rejected(diagnostic)}}
            Ok(None)=>{}
            Err(_)=>return GenesisCapture::Rejected(MemberOpenDiagnostic::Capacity),
        }
        return GenesisCapture::Pending(MemberOpenProgress{phase:MemberOpenPhase::Snapshot,completed:0,total:total as u64});
    }
    let offset=pack.as_ref().expect("genesis copy retains bytes").len();
    if offset<total{
        if grant.maximum_items==0||grant.maximum_depth==0{return GenesisCapture::Pending(replay)}
        let maximum=(total-offset).min(semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES).min(grant.maximum_copy_bytes/2).min((cx.fuel_remaining().min(semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES as u64*2)/2) as usize);
        if maximum==0{return GenesisCapture::Pending(replay)}
        let page=page.as_deref_mut().expect("live member history page");
        let copied=match request.copy_snapshot_chunk(offset,&mut page[..maximum],cx){Ok(copied) if copied!=0=>copied,Ok(_)=>return GenesisCapture::Pending(replay),Err(error)=>return GenesisCapture::Rejected(error)};
        hasher.update(&page[..copied]);
        pack.as_mut().expect("genesis copy retains bytes").extend_from_slice(&page[..copied]);
        *progress=RetainedCloneProgress{copied_items:1,copied_bytes:copied*2,..Default::default()};
        if let Err(diagnostic)=semio_framework_os_store_member_open::record_member_step(cx,*progress){return GenesisCapture::Rejected(diagnostic)}
        return GenesisCapture::Pending(MemberOpenProgress{phase:MemberOpenPhase::Snapshot,completed:(offset+copied) as u64,total:total as u64});
    }
    GenesisCapture::Complete
}

'''

def sub(text, old, new):
    assert text.count(old) == 1, (text.count(old), old[:80])
    return text.replace(old, new)

def span(text, start, end, new, keep_end=True):
    a = text.index(start)
    b = text.index(end, a)
    assert text.count(start) == 1
    return text[:a] + new + (text[b:] if keep_end else text[b + len(end):])

def main():
    if STAGE.exists():
        shutil.rmtree(STAGE)
    subprocess.run(["repo", "land", "checkout", str(STAGE), REL], cwd=ROOT, check=True)
    path = STAGE / "tree" / REL
    t = path.read_text(encoding="utf-8")
    arms = re.findall(r'^\s*Hydration::\w+ => "[^"]+",$', t, re.M)
    assert len(arms) == 34, len(arms)
    helpers = HELPERS.replace("@ARMS@", "\n".join("        " + a.strip() for a in arms))
    t = sub(t, "use semio_framework_os_store_member_open::receiving::MemberHistoryReceiving;\n", helpers + "use semio_framework_os_store_member_open::receiving::MemberHistoryReceiving;\n")
    t = sub(t, "use semio_os_store_space_member::factory::{MemberFactorySelection,", "use semio_os_store_space_member::factory::{MemberOpenDeclaration, MemberFactorySelection,")
    t = span(t, "        if cx.replacement_is_stale(self.replacement) {\n            return Err(MemberOpenDiagnostic::Stale);", "    }\n\n    fn replay_progress", "        check_open_authority(self.replacement, self.expires_at_us, cx)\n")
    t = span(t, "        let total = self.decoded_history.as_ref().map_or(1,", "    }\n\n    fn drive_active_hydration_retirement", "        open_replay_progress(self.decoded_history.as_ref())\n")
    t = span(t, "        if self.active.is_none() { return Ok(false); }\n        if cx.should_yield() { return Ok(true); }\n        let child", "    }\n\n    /// 🚀️ Admits the selected history input", "        drive_active_retirement(&mut self.active, cx, grant)\n")
    t = span(t, "        if F::OPEN_DECLARATIONS.is_empty(){return Err(MemberOpenDiagnostic::Identity)}", "    }\n\n    fn step_original_history", "        history_limits_envelope(F::OPEN_DECLARATIONS)\n")
    t = span(t, '                if cx.stage()!="member-open.snapshot.capture-genesis" { cx.set_stage("member-open.snapshot.capture-genesis"); }', '                let request = self.genesis_request.take().expect("genesis copy retains request authority");',
        '''                let replay = self.replay_progress();
                let request = self.genesis_request.as_mut().expect("genesis copy retains the admitted request");
                match capture_genesis(cx, grant, request, GenesisFields { pack: &mut self.genesis_pack, hasher: &mut self.genesis_hasher, page: &mut self.history_page, progress: &mut self.input_buffer_progress }, replay) {
                    GenesisCapture::Pending(progress) => return MemberOpenStep::Pending(progress),
                    GenesisCapture::Rejected(diagnostic) => return self.reject(diagnostic),
                    GenesisCapture::Complete => {}
                }
''')
    t = span(t, "                let stage = if hydration.active.is_some() {", "                cx.set_stage(stage);", "                let stage = hydration_stage(hydration.active.is_some(), phase);\n")
    t = sub(t, "            Phase::Hydrate => {\n                use semio_os_store_document::persisted_document_hydration::Phase as Hydration;\n", "            Phase::Hydrate => {\n")
    path.write_text(t, encoding="utf-8")

if __name__ == "__main__":
    sys.exit(main())
