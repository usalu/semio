use super::{BorrowedPackDocumentCursor, EncodeOptions, RetainedCloneGrant, turn};
use semio_framework_dsl_record::{BorrowedFieldSpec as F, BorrowedRecordSpec, BorrowedShape as B, RecordLayout};
use semio_framework_dsl_record_derive::DslRecord;

pub(crate) fn encode_document(spec:&semio_framework_dsl_record::RecordSpec,record:&semio_framework_dsl_record::RecordValue,options:&EncodeOptions)->Result<Vec<u8>,semio_framework_pack_error::PackRefusal>{
 semio_framework_pack_record_encode::encode_document_controlled(spec,record,options,&mut semio_framework_value::native_encoding::NativeEncodeControl::new(1<<30,&mut |_|true))
}
#[derive(Debug,PartialEq,DslRecord)]
pub(crate) struct Original{pub(crate) name:String,pub(crate) enabled:bool}

static FIELDS:[F;2]=[F::new(0,"name",B::Text),F::new(1,"enabled",B::Bool)];
pub(crate) fn spec()->BorrowedRecordSpec{BorrowedRecordSpec{keyword:None,layout:RecordLayout::Inline,fields:&FIELDS}}
pub(crate) fn exact(cursor:&BorrowedPackDocumentCursor)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:cursor.next_copy_byte_demand().unwrap(),maximum_capacity_bytes:cursor.next_capacity_byte_demand().unwrap(),maximum_release_bytes:0,maximum_depth:cursor.next_depth_demand().unwrap()}}
pub(crate) fn close(cursor:&mut BorrowedPackDocumentCursor){for _ in 0..300000{let demand=cursor.retirement_demands().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let(step,birth,free)=turn(grant,|effect|cursor.close(effect).unwrap());assert_eq!(birth,0);assert_eq!(free,step.progress.released_bytes);assert!(step.progress.fits(grant));if step.complete{assert!(cursor.terminal_is_empty());return;}}panic!("document owners did not close");}
