// 🧪️ Physical identity is only a guard; the caller must also validate the captured read issuer.
use super::identity::SourceIdentity;

#[test]
fn physical_identity_rejects_replaced_sources() {
 let command=Box::new(1u8);let snapshot=Box::new(2u8);let ids=vec!["layer".to_owned()];let identity=SourceIdentity::new(&*command,&*snapshot,&ids);
 assert!(identity.matches(&*command,&*snapshot,&ids));
 let other_command=Box::new(1u8);let other_snapshot=Box::new(2u8);let other_ids=ids.clone();
 assert!(!identity.matches(&*other_command,&*snapshot,&ids));
 assert!(!identity.matches(&*command,&*other_snapshot,&ids));
 assert!(!identity.matches(&*command,&*snapshot,&other_ids));
 assert!(!identity.matches(&*command,&*snapshot,&ids[..0]));
}
