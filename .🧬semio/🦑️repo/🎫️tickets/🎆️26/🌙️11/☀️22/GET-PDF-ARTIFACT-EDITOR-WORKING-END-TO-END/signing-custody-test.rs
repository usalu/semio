//! 🧪️ Focused standalone custody compile against the live implementation.
mod numbers { pub fn wipe<T: Copy + Default>(values: &mut [T]) { values.fill(T::default()); } }
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🔏️signature/🔐️signing-custody/🦀️.rs"]
mod signing_custody;
use signing_custody::*;
fn main() {
 let owner = SigningOwner { document: "doc".into(), revision: "1".into(), operation: 1, generation: 1 };
 let changed = SigningOwner { revision: "2".into(), ..owner.clone() };
 let replaced = SigningOwner { generation: 2, ..owner.clone() };
 let mut custody = SigningCustody::new(1, 8);
 let handle = custody.begin(&owner, b"pw").unwrap();
 assert_eq!(SigningHandle::from_u64(handle.to_u64()), Some(handle));
 assert_eq!(SigningHandle::from_u64(0), None);
 assert!(matches!(custody.begin(&owner, b"pw"), Err(CustodyError::Full)));
 assert!(custody.take(&owner, handle).is_none());
 assert!(matches!(custody.attach(&owner, handle, b"oversized"), Err(CustodyError::TooLarge)));
 assert!(!custody.attach(&replaced, handle, b"key").unwrap());
 assert!(custody.attach(&owner, handle, b"key").unwrap());
 assert!(!custody.attach(&owner, handle, b"other").unwrap());
 assert!(custody.take(&changed, handle).is_none());
 assert!(custody.take(&replaced, handle).is_none());
 let value = custody.take(&owner, handle).unwrap();
 assert_eq!(value.password(), b"pw");
 assert_eq!(value.key_file(), b"key");
 assert!(custody.take(&owner, handle).is_none());
 let handle = custody.begin(&owner, b"pw").unwrap();
 assert!(custody.cancel(&owner, handle));
 let handle = custody.begin(&owner, b"pw").unwrap();
 custody.retire(&owner);
 assert!(!custody.attach(&owner, handle, b"key").unwrap());
}
