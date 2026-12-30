//! 🧪️ Executes the neutral continuation scenarios against the existing thumbnail sampler.
#[path = "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🖼️row-thumbnail/🦀️.rs"]
mod existing;
use existing::{sample, Cells, SIDE};
#[path = "sparse-thumbnail-draft.rs"]
mod draft;
use draft::SparseThumbnailCursor;
#[path = "sparse-thumbnail-lifecycle.rs"]
mod lifecycle;
use lifecycle::{SparseContinuation, SparseStep};
use std::sync::Arc;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let n = |i: usize| args[i].parse::<usize>().unwrap();
    let (width, height, x, y) = (n(0), n(1), n(2), n(3));
    let mut bytes = vec![0; width * height * 4];
    for i in 0..4 { bytes[(y * width + x) * 4 + i] = n(4 + i) as u8; }
    let owner = Arc::new(()); let image = Arc::new(bytes);
    let other_owner = Arc::new(()); let other_image = Arc::new(Vec::<u8>::new());
    let mut job = SparseContinuation::new(Arc::clone(&owner), Arc::clone(&image), Vec::as_slice, width, height).unwrap_or_else(|_| panic!("fixture refused"));
    let mut events = Vec::new();
    for step in &args[8..] {
        let outcome = match step.as_str() {
            "zero" => job.advance(&owner, &image, 0),
            "advance" => job.advance(&owner, &image, 1),
            "complete" => { let mut outcome = job.advance(&owner, &image, 4096); while matches!(outcome, SparseStep::Running(_)) { outcome = job.advance(&owner, &image, 4096); } outcome },
            "cancel" => job.cancel(),
            "stale-parent" => job.advance(&other_owner, &image, 1),
            "stale-image" => job.advance(&owner, &other_image, 1),
            "close" | "close-stale" => {
                let expected_owner = if step == "close-stale" { &other_owner } else { &owner };
                let handback = job.close(expected_owner, &image).expect("first close");
                assert!(Arc::ptr_eq(&handback.owner, &owner)); assert!(Arc::ptr_eq(&handback.image, &image));
                assert!(job.close(expected_owner, &image).is_none());
                if let Some(cells) = handback.cells { assert_eq!(cells[0], [n(4) as u8, n(5) as u8, n(6) as u8, n(7) as u8]); events.push("closed:result:owners".to_owned()); }
                else { events.push("closed:none:owners".to_owned()); }
                continue
            },
            _ => panic!("unknown fixture step"),
        };
        events.push(match outcome { SparseStep::Running(work) => format!("running:{work}"), SparseStep::Ready => "ready".into(), SparseStep::Cancelled => "cancelled".into(), SparseStep::Closed => "closed".into() });
    }
    print!("["); for (index, event) in events.iter().enumerate() { if index != 0 { print!(",") } print!("\"{event}\"") } println!("]");
}
