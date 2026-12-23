//! 🧪️ The mailbox against its scripts and against a host that keeps blobs in memory.

use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::Wake;

fn hash(name: &str) -> BlobHash {
    [name.as_bytes()[0]; 32]
}

#[test]
fn scripts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    for script in fixture["scripts"].as_array().expect("scripts") {
        let mailbox = BlobMailbox::default();
        for (at, step) in script["steps"].as_array().expect("steps").iter().enumerate() {
            let context = format!("{} step {at}", script["name"]);
            let bytes = |value: &serde_json::Value| value.as_array().map(|bytes| bytes.iter().map(|byte| byte.as_u64().expect("byte") as u8).collect::<Vec<u8>>());
            if let Some(name) = step["read"].as_str() {
                let waiter = BlobWaiter::Surface(step["surface"].as_str().expect("surface").into());
                let state = match mailbox.read(hash(name), Some(&waiter)) {
                    BlobState::Pending => "pending",
                    BlobState::Present(_) => "present",
                    BlobState::Missing => "missing",
                };
                assert_eq!(Some(state), step["state"].as_str(), "{context}");
            } else if let Some(name) = step["write"].as_str() {
                mailbox.write(hash(name), bytes(&step["bytes"]).expect("bytes"));
            } else if let Some(maximum) = step["take"].as_u64() {
                let taken: Vec<String> = mailbox
                    .take_requests(maximum as usize)
                    .into_iter()
                    .map(|request| match request {
                        BlobRequest::Write { hash, .. } => format!("write {}", hash[0] as char),
                        BlobRequest::Load { hash } => format!("load {}", hash[0] as char),
                    })
                    .collect();
                assert_eq!(serde_json::json!(taken), step["requests"], "{context}");
            } else if let Some(name) = step["loaded"].as_str() {
                mailbox.loaded(hash(name), bytes(&step["bytes"]));
            } else if let Some(name) = step["written"].as_str() {
                mailbox.written(hash(name), step["stored"].as_bool().expect("stored"));
            } else if step["redraw"].is_array() {
                assert_eq!(serde_json::json!(mailbox.take_redraw()), step["redraw"], "{context}");
            } else if let Some(backlog) = step["backlog"].as_u64() {
                assert_eq!(mailbox.backlog() as u64, backlog, "{context}");
            } else {
                mailbox.retry_missing();
            }
        }
    }
}

#[derive(Default)]
struct Host {
    blobs: BTreeMap<BlobHash, Vec<u8>>,
}

impl Host {
    fn turn(&mut self, mailbox: &BlobMailbox) -> usize {
        let requests = mailbox.take_requests(32);
        for request in &requests {
            match request {
                BlobRequest::Write { hash, bytes } => {
                    self.blobs.insert(*hash, bytes.to_vec());
                    mailbox.written(*hash, true);
                }
                BlobRequest::Load { hash } => mailbox.loaded(*hash, self.blobs.get(hash).cloned()),
            }
        }
        requests.len()
    }
}

#[derive(Default)]
struct Woken(AtomicUsize);

impl Wake for Woken {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn a_file_is_written_in_pieces_and_read_back_by_another_mailbox() {
    let bytes: Vec<u8> = (0..2_000_000u32).map(|at| (at % 251) as u8 ^ (at >> 16) as u8).collect();
    let (mut host, writer) = (Host::default(), BlobMailbox::default());
    let woken = Arc::new(Woken::default());
    let waiter = BlobWaiter::Task(woken.clone().into());
    let mut write = BlobFileWrite::default();
    for piece in bytes.chunks(100_000) {
        write.push(&writer, piece).expect("push");
    }
    let written = write.finish(&writer).expect("finish");
    let total = match written.receipt(&writer, Some(&waiter)) {
        BlobReceipt::Pending(progress) => progress.total,
        other => panic!("{other:?}"),
    };
    assert_eq!(total, 32);
    while host.turn(&writer) > 0 {}
    assert_eq!(written.receipt(&writer, None), BlobReceipt::Stored);
    assert!(woken.0.load(Ordering::SeqCst) > 0);

    let reader = BlobMailbox::default();
    let surface = BlobWaiter::Surface("model".into());
    let mut read = BlobFileRead::new(&written.file).expect("read");
    let (mut steps, mut completed) = (0, 0);
    let result = loop {
        match read.step(&reader, Some(&surface), 64) {
            BlobFileState::Pending(progress) => {
                assert!(progress.completed >= completed && progress.total == bytes.len() as u64);
                completed = progress.completed;
                assert!(host.turn(&reader) > 0);
                steps += 1;
                assert!(steps < 16, "reads ask ahead instead of one blob at a time");
            }
            other => break other,
        }
    };
    assert_eq!(result, BlobFileState::Ready(bytes));
    assert_eq!(reader.take_redraw(), vec!["model".to_string()]);
}

#[test]
fn an_absent_file_is_missing_and_a_refused_write_is_not_stored() {
    let (mut host, mailbox) = (Host::default(), BlobMailbox::default());
    let mut read = BlobFileRead::new(&ByteReference { root: [7; 32], byte_size: 3 }).expect("read");
    assert!(matches!(read.step(&mailbox, None, 8), BlobFileState::Pending(_)));
    host.turn(&mailbox);
    assert_eq!(read.step(&mailbox, None, 8), BlobFileState::Missing);

    let mut write = BlobFileWrite::default();
    write.push(&mailbox, b"abc").expect("push");
    let written = write.finish(&mailbox).expect("finish");
    for request in mailbox.take_requests(8) {
        mailbox.written(request.hash(), false);
    }
    assert_eq!(written.receipt(&mailbox, None), BlobReceipt::Refused);
}

#[test]
fn the_cache_stays_bounded_and_a_dropped_blob_is_asked_again() {
    let mailbox = BlobMailbox::default();
    for at in 0..=(BLOB_CACHE_MAXIMUM_BYTES / (1 << 20)) {
        mailbox.loaded([at as u8; 32], Some(vec![0; 1 << 20]));
    }
    assert_eq!(mailbox.read([0; 32], None), BlobState::Pending);
    assert!(matches!(mailbox.read([1; 32], None), BlobState::Present(_)));
}

struct Call {
    answer: Arc<Mutex<Option<Result<Vec<u8>, ()>>>>,
}

impl Future for Call {
    type Output = Result<Vec<u8>, ()>;

    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Self::Output> {
        self.answer.lock().expect("answer").take().map_or(Poll::Pending, Poll::Ready)
    }
}

#[test]
fn the_driver_sends_within_its_limit_and_gives_the_answers_back() {
    let (mailbox, mut driver, mut sent) = (BlobMailbox::default(), BlobDriver::<Call>::default(), Vec::new());
    let mut context = Context::from_waker(Waker::noop());
    mailbox.write([1; 32], vec![1]);
    mailbox.write([2; 32], vec![2]);
    mailbox.read([3; 32], None);
    let mut turn = |driver: &mut BlobDriver<Call>, sent: &mut Vec<(BlobRequest, Arc<Mutex<Option<Result<Vec<u8>, ()>>>>)>| {
        driver.turn(&mailbox, 2, &mut context, |request| {
            let answer = Arc::new(Mutex::new(None));
            sent.push((request.clone(), answer.clone()));
            Call { answer }
        })
    };
    turn(&mut driver, &mut sent);
    turn(&mut driver, &mut sent);
    assert_eq!(sent.len(), 2);
    *sent[0].1.lock().expect("answer") = Some(Ok(address_text(&[1; 32]).into_bytes()));
    *sent[1].1.lock().expect("answer") = Some(Ok(b"another address".to_vec()));
    turn(&mut driver, &mut sent);
    assert_eq!(sent.len(), 3);
    assert_eq!(BlobWritten { file: ByteReference { root: [1; 32], byte_size: 1 }, blobs: vec![[1; 32]] }.receipt(&mailbox, None), BlobReceipt::Stored);
    assert_eq!(BlobWritten { file: ByteReference { root: [2; 32], byte_size: 1 }, blobs: vec![[2; 32]] }.receipt(&mailbox, None), BlobReceipt::Refused);
    *sent[2].1.lock().expect("answer") = Some(Err(()));
    turn(&mut driver, &mut sent);
    assert_eq!(mailbox.read([3; 32], None), BlobState::Missing);
    assert_eq!(mailbox.backlog(), 0);
}

#[test]
fn a_scope_lends_its_mailbox_and_gives_the_one_before_back() {
    let (outer, inner) = (BlobMailbox::default(), BlobMailbox::default());
    assert!(BlobScope::current().is_none());
    let first = BlobScope::enter(outer.clone(), BlobWaiter::Surface("left".into()));
    {
        let _second = BlobScope::enter(inner.clone(), BlobWaiter::Surface("right".into()));
        let (mailbox, waiter) = BlobScope::current().expect("inner");
        mailbox.read([1; 32], Some(&waiter));
    }
    assert!(inner.has_requests() && !outer.has_requests());
    inner.loaded([1; 32], None);
    assert_eq!(inner.take_redraw(), vec!["right".to_string()]);
    let (mailbox, _) = BlobScope::current().expect("outer");
    mailbox.read([2; 32], None);
    assert!(outer.has_requests());
    drop(first);
    assert!(BlobScope::current().is_none());
}

fn photo(seed: u32) -> Vec<u8> {
    (0..2_000_000u32).map(|at| (at % 251) as u8 ^ (at >> 11) as u8 ^ seed as u8).collect()
}

#[test]
fn thirty_photos_of_two_megabytes_are_stored_in_order_in_bounded_steps() {
    let (mut host, mailbox, mut import) = (Host::default(), BlobMailbox::default(), BlobImport::default());
    (0..30).for_each(|seed| import.offer(photo(seed)));
    let (mut stored, mut completed, mut steps) = (Vec::new(), 0, 0);
    loop {
        let step = import.step(&mailbox, None, 1 << 20);
        assert!(step.bytes.total == 60_000_000 && step.bytes.completed >= completed && step.bytes.completed - completed <= 1 << 20);
        assert!(mailbox.backlog() <= BLOB_IMPORT_BACKLOG + 1);
        completed = step.bytes.completed;
        stored.extend(step.stored);
        if step.state == BlobImportState::Done {
            break;
        }
        assert_eq!(step.state, BlobImportState::Working);
        host.turn(&mailbox);
        steps += 1;
        assert!(steps < 1_000);
    }
    assert_eq!(stored.iter().map(|(place, _)| *place).collect::<Vec<_>>(), (0..30).collect::<Vec<_>>());
    let reader = BlobMailbox::default();
    for (place, file) in stored {
        let mut read = BlobFileRead::new(&file).expect("read");
        let bytes = loop {
            match read.step(&reader, None, 64) {
                BlobFileState::Ready(bytes) => break bytes,
                BlobFileState::Missing => panic!("photo {place} is missing"),
                BlobFileState::Pending(_) => assert!(host.turn(&reader) > 0),
            }
        };
        assert!(bytes == photo(place as u32), "photo {place}");
    }
}

#[test]
fn an_empty_or_refused_file_fails_the_import_at_its_place() {
    let (mailbox, mut import) = (BlobMailbox::default(), BlobImport::default());
    import.offer(vec![1]);
    import.offer(Vec::new());
    assert_eq!(import.step(&mailbox, None, 16).state, BlobImportState::Failed(1));
    let mut import = BlobImport::default();
    import.offer(vec![2]);
    assert_eq!(import.step(&mailbox, None, 16).state, BlobImportState::Working);
    for request in mailbox.take_requests(8) {
        mailbox.written(request.hash(), false);
    }
    let step = import.step(&mailbox, None, 16);
    assert_eq!((step.stored, step.state), (Vec::new(), BlobImportState::Failed(0)));
}

#[test]
fn every_instance_owns_its_own_mailbox_until_it_is_released() {
    let (first, second) = (BlobMailbox::of_instance(901), BlobMailbox::of_instance(902));
    first.write(hash("a"), vec![1]);
    assert_eq!((BlobMailbox::of_instance(901).backlog(), second.backlog()), (1, 0));
    assert!(BlobMailbox::instances().iter().any(|(instance, _)| *instance == 902));
    BlobMailbox::release_instance(901);
    BlobMailbox::release_instance(902);
    assert_eq!(BlobMailbox::of_instance(901).backlog(), 0);
    BlobMailbox::release_instance(901);
}
