use std::{path::PathBuf, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::{Duration, Instant}};
use inventory::{Update, cache_path, registry_at, start_projected};
use launcher::LauncherCatalogue;
fn main() {
 let args: Vec<_> = std::env::args().collect();
 let root = PathBuf::from(&args[1]);
 let scenario = &args[2];
 if scenario != "cold" { let _ = registry_at(&root, &cache_path(&root)); }
 if scenario == "new-project" { let p = root.join("new/📋️project.json"); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, r#"{"name":"fresh","targets":{"verify":{}}}"#).unwrap(); }
 if scenario == "changed-known" { std::fs::write(root.join("📋️project.json"),r#"{"name":"workspace","targets":{"extra":{}}}"#).unwrap(); }
 let samples=Arc::new(Mutex::new(Vec::new())); let observed=samples.clone(); let begin=Instant::now();
 let job=start_projected(&root,false,move |registry,cancel| {let now=Instant::now(); let value=LauncherCatalogue::prepare(registry,cancel); observed.lock().unwrap().push(now.elapsed().as_micros()); value});
 let mut phases=Vec::new(); loop {match job.receiver.recv_timeout(Duration::from_secs(30)).unwrap() {Update::Ready(_, phase)=>phases.push(phase),Update::Failed(error)=>panic!("{error}"),Update::Finished=>break}}
 let elapsed=begin.elapsed().as_micros();let registry=job.registry().unwrap();let stop=AtomicBool::new(false);
 let mut prior=Vec::new(); for _ in 0..15 {let t=Instant::now();let _=LauncherCatalogue::prepare(registry.clone(),&stop).unwrap();prior.push(t.elapsed().as_micros());}
 println!("{{\"scenario\":\"{}\",\"phases\":{:?},\"projectionUs\":{:?},\"elapsedUs\":{},\"legacyProjectionSamplesUs\":{:?},\"cancelled\":{}}}",scenario,phases,samples.lock().unwrap(),elapsed,prior,stop.load(Ordering::Relaxed));
}
