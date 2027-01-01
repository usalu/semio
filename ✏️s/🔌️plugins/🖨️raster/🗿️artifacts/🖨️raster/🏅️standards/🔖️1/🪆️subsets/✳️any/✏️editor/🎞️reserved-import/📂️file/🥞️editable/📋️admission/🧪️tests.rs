//! 🧪️ Covers the real editor Source and owned Photoshop admission in the same operation.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

#[test]
fn original_psd_file_admission_hands_off_verified_editable_media() {
    let mut caller=OriginalWorkFixture::new();
    let grant=OriginalWorkFixture::stock();
    let mut input=Some(include_bytes!("../../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd").to_vec());
    let pointer=input.as_ref().unwrap().as_ptr();
    let mut reader=PsdFileAdmission::default();
    let mut state=PsdFileAdmissionStep::Pending;
    for _ in 0..1024 {
        state=caller.work_turn(grant,4096,|cx|reader.advance(&mut input,cx)).unwrap();
        if state==PsdFileAdmissionStep::Editable {break}
    }
    assert_eq!(state,PsdFileAdmissionStep::Editable);
    assert!(input.is_none());
    let mut output=None;
    caller.work_turn(grant,0,|cx|{
        assert!(!reader.transfer_document(&mut output,cx)?);
        Ok(())
    }).unwrap();
    assert!(output.is_none());
    caller.work_turn(grant,2,|cx|{
        assert!(reader.transfer_document(&mut output,cx)?);
        Ok(())
    }).unwrap();
    let document=output.unwrap();
    assert_eq!(document.len(),4);
    assert_eq!(document.source_bytes().as_ptr(),pointer);
    assert!(document.event(2).unwrap().mask().is_some());
    reader.document=Some(document);
    reader.cancel();
    for _ in 0..1024 {
        if reader.terminal_is_empty() {break}
        caller.turn(grant,|cx|cx.with_original_retirement(|cx|{
            let demand=reader.close_demands(4096)?;
            semio_framework_job::close_original_effect_step(cx,demand,|effect|reader.close_step(4096,effect))?;
            Ok(())
        })).unwrap();
    }
    assert!(reader.terminal_is_empty());
    caller.finish();
}
