//! 🧪️ Concurrent original cache admissions revalidate their insertion cursors.
use super::*;
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};

#[test]
fn concurrent_original_cache_admissions_revalidate_before_commit(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔀️concurrent.json")).unwrap();
 let hashes=law["nodeHashes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()).collect::<Vec<_>>();
 let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:128<<20,maximum_capacity_bytes:256<<20,maximum_release_bytes:512<<20,maximum_depth:4096};
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096};
 let cache=NeuralCache::new();let mut callers=[OriginalJobFixtureCaller::admit(OperationId(101),Generation(1),stock,||Some(1000),1500,32768),OriginalJobFixtureCaller::admit(OperationId(102),Generation(1),stock,||Some(1000),1500,32768)];
 let mut inserts:Vec<_>=callers.iter_mut().zip(&hashes).map(|(caller,hash)|caller.turn(grant,|cx|NeuralCacheInsert::new(&cache,*hash,Dictionary::new(),cx).map_err(|(failure,_)|failure)).unwrap().unwrap()).collect();
 for i in 0..2{for turn in 0..10000{if inserts[i].phase==1{break}callers[i].turn(grant,|cx|inserts[i].step(&cache,cx)).unwrap();assert!(turn<9999)}}
 assert!(callers[0].turn(grant,|cx|inserts[0].step(&cache,cx)).unwrap());
 assert!(!callers[1].turn(grant,|cx|inserts[1].step(&cache,cx)).unwrap());assert_eq!(inserts[1].phase,0);
 for turn in 0..10000{if inserts[1].terminal_is_empty(){break}callers[1].turn(grant,|cx|inserts[1].step(&cache,cx)).unwrap();assert!(turn<9999)}
 assert_eq!(cache.len(),law["expectedEntries"].as_u64().unwrap() as usize);for hash in hashes{assert!(cache.contains(hash));}
 cache.retire_cold();for caller in callers{caller.retire(stock);}
}
