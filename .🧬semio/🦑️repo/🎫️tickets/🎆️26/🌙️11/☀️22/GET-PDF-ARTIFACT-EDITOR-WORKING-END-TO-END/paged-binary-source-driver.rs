use std::{env, fs};

fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let source = fs::read_to_string(&args[0]).unwrap();
    let window = args[2].parse::<usize>().unwrap();
    let reject = args[3] == "reject";
    let max_work: u64 = args[4].parse().unwrap();
    let limits = |items| RetainedCloneGrant {
        maximum_items: items,
        maximum_copy_bytes: 4096 * 32,
        maximum_capacity_bytes: 0,
        maximum_release_bytes: 0,
        maximum_depth: 1,
    };
    let input = |data| BinarySourceInput {
        mime: "image/jpeg", data,
        min_bytes: 1, max_source_bytes: 8*1024*1024, max_bytes: 2*1024*1024, max_work,
    };
    let mut baseline = mounted::BinarySourceJob::new(mounted::BinarySourceInput {
        mime: "image/jpeg", data: &source,
        min_bytes: 1, max_source_bytes: 8*1024*1024, max_bytes: 2*1024*1024, max_work,
    }).unwrap();
    let large = RetainedCloneGrant { maximum_capacity_bytes: 2*1024*1024, ..limits(4096) };
    let baseline_error = loop {
        match baseline.advance(&source, large) {
            Ok((progress, _)) if progress.done => break None,
            Ok(_) => {}
            Err(error) => break Some(error.to_string()),
        }
    };
    let mut image = PagedBinarySource::new(input(&source)).unwrap();
    let mut page = [0xa5; 4096];
    let mut written = 0;
    let mut chunks = Vec::new();
    let snapshot = image.progress();
    let other = source.clone();
    if !source.is_empty() { assert!(image.advance_to(&other, &mut page, limits(4096), 4096).is_err()); }
    assert_eq!(image.progress(), snapshot);
    assert_eq!(image.advance_to(&source, &mut page, limits(0), 4096), Ok(0));
    assert_eq!(image.progress(), snapshot);
    let short_copy = RetainedCloneGrant { maximum_copy_bytes: 31, ..limits(4096) };
    assert_eq!(image.advance_to(&source, &mut page, short_copy, 4096), Ok(0));
    assert_eq!(image.progress(), snapshot);
    assert!(page.iter().all(|n| *n == 0xa5));
    let mut yielded = false;
    for _ in 0..10_000_000 {
        match image.advance_to(&source, &mut page[written..window], limits(4096), 4096) {
            Ok(count) => {
                assert!(count <= window-written);
                assert!(image.last_turn_progress().fits(limits(4096)));
                assert!(image.last_turn_work() <= 4096);
                written += count;
                assert_eq!(image.progress().bytes, chunks.len()*window+written);
                if written == window || image.progress().done && written != 0 {
                    assert!(page[written..].iter().all(|n| *n == 0xa5));
                    chunks.push(page[..written].to_vec());
                    written = 0;
                    page.fill(0xa5);
                    let snapshot = image.progress();
                    assert_eq!(image.advance_to(&source, &mut [], limits(4096), 4096), Ok(0));
                    if snapshot.bytes < snapshot.total_bytes { assert_eq!(image.progress(), snapshot); }
                    if !reject && !yielded && snapshot.bytes < snapshot.total_bytes && snapshot.total_bytes > 7 {
                        let mut cancelled = PagedBinarySource::new(input(&source)).unwrap();
                        let mut scratch = [0; 7];
                        while cancelled.progress().bytes < 7 {
                            cancelled.advance_to(&source, &mut scratch, limits(4096), 4096).unwrap();
                        }
                        let snapshot = cancelled.progress();
                        cancelled.cancel();
                        assert!(matches!(cancelled.advance_to(&source, &mut scratch, limits(4096), 4096), Err(BinarySourceError::Cancelled)));
                        assert_eq!(cancelled.progress(), snapshot);
                        yielded = true;
                    }
                }
                if image.progress().done {
                    assert!(!reject && baseline_error.is_none());
                    let decoded = chunks.concat();
                    assert_eq!(decoded.as_slice(), baseline.result().unwrap());
                    fs::write(&args[1], decoded).unwrap();
                    return;
                }
            }
            Err(error) => {
                assert!(reject);
                assert_eq!(baseline_error.as_deref(), Some(error.to_string().as_str()));
                if max_work == 10_000_000 {
                    assert_eq!(image.progress().bytes, 0);
                    assert!(chunks.is_empty());
                } else {
                    assert!(image.progress().bytes > 0);
                    assert_eq!(image.progress().bytes, chunks.len()*window+written+image.last_output_bytes);
                    assert!(page[written+image.last_output_bytes..].iter().all(|byte| *byte == 0xa5));
                }
                assert_eq!(image.advance_to(&source, &mut page, limits(4096), 4096), Err(error));
                return;
            }
        }
    }
    panic!("frontier stalled: {:?}", image.progress());
}
