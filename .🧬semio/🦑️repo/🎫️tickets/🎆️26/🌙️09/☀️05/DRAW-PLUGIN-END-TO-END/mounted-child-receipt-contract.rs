type ChildPublicationParentAuthority = (u32,u64,u32,[u8;32],u64);
#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧾️child-receipt/🦀️.rs"]
mod mounted_child_receipt;
#[test]
fn receipt_preserves_parent_and_result_authorities() {
 let parent:ChildPublicationParentAuthority=(7,8,9,[10;32],11);
 let value=mounted_child_receipt::MountedChildPublishedReceipt {instance_id:7,operation:12,parent,generation:13,revision:[14;32],incarnation:Some(15)};
 let copy=value;
 assert_eq!(copy.parent,parent);assert_eq!(copy,value);
 assert_ne!(copy,mounted_child_receipt::MountedChildPublishedReceipt{incarnation:None,..value});
 assert_ne!(copy,mounted_child_receipt::MountedChildPublishedReceipt{revision:[16;32],..value});
}
