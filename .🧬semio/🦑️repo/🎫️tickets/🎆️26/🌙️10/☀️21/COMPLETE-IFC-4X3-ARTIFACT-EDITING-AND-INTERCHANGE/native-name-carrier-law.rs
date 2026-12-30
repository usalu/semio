//! 🧪 Borrowed source custody law, independent of the native scheduler.
#[path = "native-name-carrier-kernel.rs"] mod carrier;
use carrier::Carrier;
#[test]
fn exact_borrowed_owner_frontier_selection_retire_and_cancel() {
 let source=String::from("snapshot"); let other=source.clone(); let revision=[0xaa;32];
 let mut carrier=Carrier::capture(&source,revision,7,16).unwrap();
 assert!(carrier.matches(&source,revision,7,16,false));
 let mut suffix=revision;suffix[31]^=1;
 assert!(!carrier.matches(&source,suffix,7,16,false));
 assert!(!carrier.matches(&source,revision,8,16,false));
 assert!(!carrier.matches(&source,revision,7,17,false));
 assert!(!carrier.matches(&other,revision,7,16,false));
 assert!(!carrier.matches(&source,revision,7,16,true));
 carrier.retire();assert!(!carrier.matches(&source,revision,7,16,false));
 assert!(Carrier::capture(&source,revision,7,0).is_none());
}
