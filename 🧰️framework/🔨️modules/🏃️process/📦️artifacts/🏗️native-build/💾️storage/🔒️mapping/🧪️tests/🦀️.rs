use super::*;
use std::path::Path;
use std::sync::atomic::AtomicUsize;

fn binding() -> Binding { Binding { root: "/pool/p/m".to_owned(), identity: "mapping-test".to_owned(), lease_directory: "/pool/leases".to_owned() } }

fn mapping() -> Mapping { Mapping::new(Arc::new(Local::default())) }

fn never() -> bool { false }

#[test]
fn the_bounds_are_the_mapping_protocol_of_the_schema() {
    assert_eq!(limits(), Limits { owners: 32, pending: 32, descendants: 64 });
    assert_eq!(resource("/r"), "native-storage-mapping:/r");
}

#[test]
fn a_hundred_concurrent_reads_complete_inside_the_owner_table() {
    let (mapping, inside, peak) = (mapping(), AtomicUsize::new(0), AtomicUsize::new(0));
    let rows: Vec<usize> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..100).map(|index| { let (mapping, inside, peak) = (&mapping, &inside, &peak); scope.spawn(move || mapping.read(&binding(), &never, |_| { let now = inside.fetch_add(1, Ordering::SeqCst) + 1; peak.fetch_max(now, Ordering::SeqCst); std::thread::sleep(Duration::from_millis(3)); inside.fetch_sub(1, Ordering::SeqCst); Ok(index) }).unwrap()) }).collect();
        handles.into_iter().map(|handle| handle.join().unwrap()).collect()
    });
    assert_eq!(rows, (0..100).collect::<Vec<_>>());
    assert!(peak.load(Ordering::SeqCst) <= 32);
    let queue = mapping.queue();
    assert_eq!((queue.shared.count, queue.retained_slots, queue.waiting_for_slot, queue.waiting_for_grant, queue.shared_holders), (100, 0, 0, 0, 0));
}

#[test]
fn shared_readers_are_inside_together_and_the_33rd_waits_for_a_slot_not_the_lease() {
    let (mapping, inside, peak, saw_slot_wait) = (mapping(), AtomicUsize::new(0), AtomicUsize::new(0), AtomicBool::new(false));
    std::thread::scope(|scope| {
        for _ in 0..40 { let (mapping, inside, peak) = (&mapping, &inside, &peak); scope.spawn(move || mapping.read(&binding(), &never, |_| { let now = inside.fetch_add(1, Ordering::SeqCst) + 1; peak.fetch_max(now, Ordering::SeqCst); std::thread::sleep(Duration::from_millis(150)); inside.fetch_sub(1, Ordering::SeqCst); Ok(()) }).unwrap()); }
        for _ in 0..30 { if mapping.queue().waiting_for_slot > 0 { saw_slot_wait.store(true, Ordering::SeqCst); } std::thread::sleep(Duration::from_millis(5)); }
    });
    assert_eq!(peak.load(Ordering::SeqCst), 32);
    assert!(saw_slot_wait.load(Ordering::SeqCst));
}

#[test]
fn an_exclusive_writer_excludes_readers_until_it_is_released() {
    let mapping = mapping();
    let writer = mapping.write(&binding(), &never).unwrap();
    assert!(writer.exclusive());
    let cancelled = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let reader = scope.spawn(|| mapping.read(&binding(), &|| cancelled.load(Ordering::SeqCst), |_| Ok(())));
        std::thread::sleep(Duration::from_millis(80));
        assert_eq!((mapping.queue().waiting_for_grant, mapping.queue().exclusive_holders), (1, 1));
        cancelled.store(true, Ordering::SeqCst);
        assert_eq!(reader.join().unwrap().unwrap_err(), "cancelled");
    });
    drop(writer);
    assert!(mapping.read(&binding(), &never, |_| Ok(())).is_ok());
    assert_eq!(mapping.queue().retained_slots, 0);
}

#[test]
fn an_operation_after_release_or_beyond_the_pending_table_is_refused() {
    let mapping = mapping();
    let writer = mapping.write(&binding(), &never).unwrap();
    assert_eq!(writer.operate(&binding(), || Ok(1)).unwrap(), 1);
    let other = Binding { identity: "other".to_owned(), ..binding() };
    assert!(writer.operate(&other, || Ok(())).unwrap_err().contains("Exact live"));
    let nested = (0..32).try_fold(Vec::new(), |mut rows, _| { rows.push(std::sync::mpsc::channel::<()>()); Some(rows) }).unwrap();
    drop(nested);
    let held = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..32 { scope.spawn(|| writer.operate(&binding(), || { held.fetch_add(1, Ordering::SeqCst); std::thread::sleep(Duration::from_millis(200)); Ok(()) }).unwrap()); }
        std::thread::sleep(Duration::from_millis(80));
        assert_eq!(held.load(Ordering::SeqCst), 32);
        assert!(writer.operate(&binding(), || Ok(())).unwrap_err().contains("exhausted"));
    });
    writer.close();
    assert!(writer.operate(&binding(), || Ok(())).unwrap_err().contains("Released"));
}

#[test]
fn a_binding_must_be_exact_and_finite() {
    let mapping = mapping();
    for bad in [Binding { root: "relative".to_owned(), ..binding() }, Binding { identity: String::new(), ..binding() }, Binding { identity: "x".repeat(4097), ..binding() }, Binding { lease_directory: "leases".to_owned(), ..binding() }] {
        assert!(mapping.read(&bad, &never, |_| Ok(())).unwrap_err().contains("binding"));
    }
}

#[test]
fn the_registry_grant_shares_readers_excludes_a_writer_and_honours_cancellation() {
    let directory = std::fs::canonicalize(std::env::temp_dir()).unwrap().join(format!("semio-mapping-registry-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    let kernel = Registry::new(&directory).unwrap();
    let (first, second) = (kernel.acquire("r", false, &never).unwrap(), kernel.acquire("r", false, &never).unwrap());
    let cancelled = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| kernel.acquire("r", true, &|| cancelled.load(Ordering::SeqCst)).map(|_| ()));
        std::thread::sleep(Duration::from_millis(80));
        cancelled.store(true, Ordering::SeqCst);
        assert_eq!(writer.join().unwrap().unwrap_err(), "cancelled");
    });
    drop((first, second));
    let writer = kernel.acquire("r", true, &never).unwrap();
    assert_eq!(kernel.acquire("r", false, &|| true).err().as_deref(), Some("cancelled"));
    assert!(kernel.acquire("other", true, &never).is_ok());
    drop(writer);
    assert!(kernel.acquire("r", true, &never).is_ok());
    assert!(Registry::new(Path::new("relative")).is_err());
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn a_mapping_over_the_registry_grant_serves_a_reader_and_a_writer() {
    let directory = std::fs::canonicalize(std::env::temp_dir()).unwrap().join(format!("semio-mapping-over-registry-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    let mapping = Mapping::new(Arc::new(Registry::new(&directory).unwrap()));
    assert!(mapping.read(&binding(), &never, |_| Ok(())).is_ok());
    let writer = mapping.write(&binding(), &never).unwrap();
    assert!(writer.exclusive());
    drop(writer);
    assert_eq!(mapping.queue().retained_slots, 0);
    let _ = std::fs::remove_dir_all(directory);
}
