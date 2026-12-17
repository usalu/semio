use semio_framework_pack_record_retained::BoundPackDocument;
use semio_framework_replication_codec::PackLimits;
use semio_framework_value::RetainedAllocationEffect;
fn mutate_while_owner_alive(source:&mut Vec<u8>,effect:&mut RetainedAllocationEffect<'_>){let owner=BoundPackDocument::new(source.as_slice(),[0;32],PackLimits::default(),1<<20,effect).unwrap();source[0]=0;let _=owner.is_complete();}
