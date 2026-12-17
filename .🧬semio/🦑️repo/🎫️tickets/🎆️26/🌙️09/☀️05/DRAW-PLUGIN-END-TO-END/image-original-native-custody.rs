//! 🧪️ Exercises cached real original-media picker authority under funded fixture turns.
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin_decl_media::original_media::{OriginalMediaLoan, RawMediaIntent, RawMediaPicker, RAW_MEDIA_BYTES, ORIGINAL_MEDIA_COMMAND_KIND, Control, ResultCode, Transport};
fn grant()->RetainedCloneGrant { RetainedCloneGrant { maximum_items: 128, maximum_copy_bytes: 1<<20, maximum_capacity_bytes: 1<<20, maximum_release_bytes: 1<<20, maximum_depth: 64 } }
#[test]
fn issued_picker_requires_paid_source_and_retires() {
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(801),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<20);
 caller.retain_dispatch().unwrap();
 let rev=[9u8;32];let loan=OriginalMediaLoan{operation_id:801,generation:1,instance_id:4,document_id:"drawing",base_revision:&rev};
 let mut offered=None;
 let zero=caller.turn(grant(),|cx|cx.with_original_work_loan(0,u64::MAX,|cx|RawMediaIntent::issue(loan,[0;8],ORIGINAL_MEDIA_COMMAND_KIND,RAW_MEDIA_BYTES,&mut offered,cx))).unwrap();
 assert!(!zero && offered.is_none());
 let denied=caller.turn(grant(),|cx|cx.with_original_work_loan(RawMediaIntent::ISSUE_WORK-1,u64::MAX,|cx|RawMediaIntent::issue(loan,[0;8],ORIGINAL_MEDIA_COMMAND_KIND,RAW_MEDIA_BYTES,&mut offered,cx))).unwrap();
 assert!(!denied && offered.is_none());
 let admitted=caller.turn(grant(),|cx|RawMediaIntent::issue(loan,[0;8],ORIGINAL_MEDIA_COMMAND_KIND,RAW_MEDIA_BYTES,&mut offered,cx)).unwrap();
 assert!(admitted);assert_eq!(offered.as_ref().unwrap().loan(),loan);
 let mut picker=RawMediaPicker::empty();
 let other=OriginalMediaLoan{document_id:"other",..loan};
 assert!(caller.turn(grant(),|cx|picker.admit_issued(&mut offered,other,cx)).is_err());
 assert!(offered.is_some());
 assert!(caller.turn(grant(),|cx|picker.admit_issued(&mut offered,loan,cx)).unwrap());
 assert!(offered.is_none());assert_eq!(picker.issued_loan(),Some(loan));
 let wrong=Transport{owner:5,seq:1,kind:ORIGINAL_MEDIA_COMMAND_KIND,extent:4};
 let begin=Control::Begin{name:"sample.png",media_type:"image/png"};
 assert_eq!(caller.turn(grant(),|cx|picker.control(loan,loan,wrong,begin,cx).map(|ack|ack.result)).unwrap(),ResultCode::Refused);
 let transport=Transport{owner:4,..wrong};
 assert_eq!(caller.turn(grant(),|cx|picker.control(loan,loan,transport,begin,cx).map(|ack|ack.result)).unwrap(),ResultCode::Accepted);
 assert_eq!(caller.turn(grant(),|cx|picker.control(loan,loan,transport,Control::Cancel,cx).map(|ack|ack.result)).unwrap(),ResultCode::Pending);
 caller.cancel().cancel_now();
 for _ in 0..10000 {if picker.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|picker.close(cx))).unwrap();}
 assert!(picker.terminal_is_empty());caller.retire(grant());
}
