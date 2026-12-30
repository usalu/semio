//! 🧪 Bounded committed witness and admission comparison laws.
#[path = "native-name-witness.rs"] mod witness;
use witness::{Locale, Witness};
#[test]
fn exact_authority_and_retirement() {
 let rev=[0xaa;32]; let mut w=Witness::capture(rev,7,16,"inspector",Locale::En,"Demo Wall").unwrap();
 assert!(w.admits(rev,7,16,"inspector",Locale::En,"Demo Wall",false));
 let mut changed=rev; changed[31]^=1;
 assert!(!w.admits(changed,7,16,"inspector",Locale::En,"Demo Wall",false));
 assert!(!w.admits(rev,8,16,"inspector",Locale::En,"Demo Wall",false));
 assert!(!w.admits(rev,7,17,"inspector",Locale::En,"Demo Wall",false));
 assert!(!w.admits(rev,7,16,"other",Locale::En,"Demo Wall",false));
 assert!(!w.admits(rev,7,16,"inspector",Locale::De,"Demo Wall",false));
 assert!(!w.admits(rev,7,16,"inspector",Locale::En,"changed",false));
 assert!(!w.admits(rev,7,16,"inspector",Locale::En,"Demo Wall",true));
 w.retire();assert!(!w.admits(rev,7,16,"inspector",Locale::En,"Demo Wall",false));
 assert!(Witness::capture(rev,7,0,"inspector",Locale::En,"x").is_none());
 assert!(Witness::capture(rev,7,16,"inspector",Locale::En,&"a".repeat(1021)).is_none());
}
