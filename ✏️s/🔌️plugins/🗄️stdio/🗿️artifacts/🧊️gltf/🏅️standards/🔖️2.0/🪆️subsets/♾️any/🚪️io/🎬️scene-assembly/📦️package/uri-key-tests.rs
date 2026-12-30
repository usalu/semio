//! 🧪️ Funded relative URI keys follow the package resolver and preserve original ownership.
use super::*;
use semio_framework_value::{effect_fixture,RetainedCloneGrant};
fn exact(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn close(key:&mut PackageUriKey){
 if !key.is_closing(){assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),1,&mut None,|e|key.begin_close(e)).unwrap().is_none());let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1024,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};effect_fixture::with_effect(g,1,&mut None,|e|key.begin_close(e)).unwrap().unwrap();}
 while let Some((d,w))=key.close_demand().unwrap(){assert!(effect_fixture::with_effect(exact(d),w-1,&mut None,|e|key.close(e)).unwrap().is_none());let p=effect_fixture::with_effect(exact(d),w,&mut None,|e|key.close(e)).unwrap().unwrap();assert!(p.fits(exact(d)));}
 assert!(key.terminal_is_empty());
}
#[test]
fn neutral_uri_keys_match_package_resolver_under_exact_turns(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("uri-key-cases.json")).unwrap();
 for case in cases.as_array().unwrap(){let base=case["base"].as_str().unwrap();let uri=case["uri"].as_str().unwrap();let(d,w)=PackageUriKey::birth_demand();
  assert!(effect_fixture::with_effect(RetainedCloneGrant::default(),w,&mut None,|e|PackageUriKey::new(base.as_bytes(),uri,e)).unwrap().is_none());
  let mut key=effect_fixture::with_effect(exact(d),w,&mut None,|e|PackageUriKey::new(base.as_bytes(),uri,e)).unwrap().unwrap().0;
  let foreign=format!("{uri}");assert!(key.next_demand(base.as_bytes(),&foreign).is_err());
  while let Some((d,w))=key.next_demand(base.as_bytes(),uri).unwrap(){assert!(effect_fixture::with_effect(exact(d),w-1,&mut None,|e|key.advance(base.as_bytes(),uri,e)).unwrap().is_none());let mut actual=None;let p=effect_fixture::with_effect(exact(d),w,&mut actual,|e|key.advance(base.as_bytes(),uri,e)).unwrap().unwrap();assert!(p.fits(exact(d)));if let Some(c)=actual{assert_eq!(c,p.retained_capacity_bytes)}}
  let original=super::super::resource_path(base,uri);
  match key.result().unwrap(){UriKeyResult::Key(bytes)=>{assert_eq!(Some(std::str::from_utf8(bytes).unwrap()),case["key"].as_str());assert_eq!(Some(bytes),original.unwrap().as_deref().map(str::as_bytes));let address=bytes.as_ptr();assert_eq!(address,match key.result().unwrap(){UriKeyResult::Key(bytes)=>bytes.as_ptr(),_=>unreachable!()})},UriKeyResult::Unresolved=>{assert_eq!(case["unresolved"],true);assert!(original.unwrap().is_none())},UriKeyResult::Unsafe=>{assert_eq!(case["unsafe"],true);assert!(original.is_err())}}
  close(&mut key);
 }
}
#[test]
fn cancellation_releases_partial_input(){let base=b"folder";let uri="a%20b.bin";let(d,w)=PackageUriKey::birth_demand();let mut key=effect_fixture::with_effect(exact(d),w,&mut None,|e|PackageUriKey::new(base,uri,e)).unwrap().unwrap().0;while key.phase!=Phase::Decode{let(d,w)=key.next_demand(base,uri).unwrap().unwrap();effect_fixture::with_effect(exact(d),w,&mut None,|e|key.advance(base,uri,e)).unwrap().unwrap();}close(&mut key)}
