use super::*;

#[test]
fn owner_release_is_affine_and_generation_fenced(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️owner.json")).unwrap();
 let backend=DbIoBackendControl::Filesystem{slot:fixture["backendSlot"].as_u64().unwrap() as u16,generation:1};
 let key=DbIoPayloadIngressKey{backend,slot:fixture["stageSlot"].as_u64().unwrap() as u16,generation:fixture["firstGeneration"].as_u64().unwrap()};
 let length=fixture["length"].as_u64().unwrap();
 let (old,old_release)=DbIoPayloadIngress::new(key,length).unwrap();
 assert_eq!(old.key(),key);assert_eq!(old.length(),length);assert!(!old_release.requested());
 let next=DbIoPayloadIngressKey{generation:fixture["nextGeneration"].as_u64().unwrap(),..key};
 assert!(DbIoPayloadIngress::new(next,length).is_err());
 drop(old_release);
 let (owner,release)=DbIoPayloadIngress::new(next,length).unwrap();
 drop(old);assert!(!release.requested());assert!(!db_io_payload_ingress_release_pending(backend));
 drop(owner);assert!(release.requested());assert!(db_io_payload_ingress_release_pending(backend));
 drop(release);assert!(!db_io_payload_ingress_release_pending(backend));
 assert!(DbIoPayloadIngress::new(DbIoPayloadIngressKey{generation:0,..next},length).is_err());
 assert!(DbIoPayloadIngress::new(DbIoPayloadIngressKey{slot:32,..next},length).is_err());
}
