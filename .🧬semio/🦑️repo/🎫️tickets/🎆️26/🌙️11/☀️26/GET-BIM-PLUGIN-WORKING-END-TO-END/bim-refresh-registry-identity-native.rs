use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
fn next(counter:&AtomicU64)->Option<u64>{counter.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|value|value.checked_add(1)).ok()}
#[test] fn ids_are_unique_and_exhaustion_stays_exhausted(){
 let counter=Arc::new(AtomicU64::new(1));let handles:Vec<_>=(0..4).map(|_|{let c=Arc::clone(&counter);std::thread::spawn(move || (0..256).map(|_|next(&c).unwrap()).collect::<Vec<_>>())}).collect();let mut ids:Vec<_>=handles.into_iter().flat_map(|h|h.join().unwrap()).collect();ids.sort_unstable();ids.dedup();assert_eq!(ids.len(),1024);counter.store(u64::MAX,Ordering::Relaxed);assert_eq!(next(&counter),None);assert_eq!(next(&counter),None);
}
