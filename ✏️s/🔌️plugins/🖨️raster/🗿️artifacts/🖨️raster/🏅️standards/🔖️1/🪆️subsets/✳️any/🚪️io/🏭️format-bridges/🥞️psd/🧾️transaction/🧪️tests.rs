//! 🧪️ Neutral exact-name vectors and bounded custody.
use super::*;
use semio_framework_value::retained_clone::RetainedCloneGrant;
#[path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 4 } }

#[test]
fn exact_names_are_decoded_in_paid_turns() {
    for line in include_str!("🔣️names.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let source: Vec<u8> = fields[1].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap()).collect();
        let encoding = if fields[0] == "ascii" { PsdNameEncoding::Ascii } else { PsdNameEncoding::Utf16Be };
        let name = PsdSemanticName { span: PsdSourceSpan { start: 0, end: source.len() }, encoding };
        let mut work = RasterPsdNameWork::new(name, source.len()).unwrap();
        while !work.is_ready() {
            let receipt = original_effect::with_effect(grant(), 1, &mut None, |effect| work.advance(&source, effect)).unwrap();
            assert_eq!(receipt.copied_items, 1);
        }
        let result = original_effect::with_effect(grant(), 1, &mut None, |effect| work.take(effect)).unwrap().unwrap().0;
        assert_eq!(result, fields[2]);
    }
}

#[test]
fn short_grants_and_cancellation_preserve_private_name() {
    let name = PsdSemanticName { span: PsdSourceSpan { start: 0, end: 2 }, encoding: PsdNameEncoding::Ascii };
    let mut work = RasterPsdNameWork::new(name, 2).unwrap();
    let short = RetainedCloneGrant { maximum_capacity_bytes: 1, ..grant() };
    assert_eq!(original_effect::with_effect(short, 1, &mut None, |effect| work.advance(b"ab", effect)).unwrap().copied_items, 0);
    assert_eq!(work.position(), 0);
    work.cancel();
    assert!(matches!(original_effect::with_effect(grant(), 1, &mut None, |effect| work.advance(b"ab", effect)), Err(RasterPsdNameError::Stopped)));
}

#[test]
fn cancelled_name_retires_under_original_grants() {
    let name = PsdSemanticName { span: PsdSourceSpan { start: 0, end: 2 }, encoding: PsdNameEncoding::Ascii };
    let mut work = RasterPsdNameWork::new(name, 2).unwrap();
    original_effect::with_effect(grant(), 1, &mut None, |effect| work.advance(b"ab", effect)).unwrap();
    original_effect::with_effect(grant(), 1, &mut None, |effect| work.advance(b"ab", effect)).unwrap();
    work.cancel();
    let mut owner = Some(work);
    let mut retirement = semio_framework_value::retained_clone::RetainedCloneClose::default();
    original_effect::with_effect(grant(), 1, &mut None, |effect| retirement.begin_granted(&mut owner, effect)).result.unwrap();
    for _ in 0..32 {
        if retirement.is_empty() { break; }
        let step = original_effect::with_effect(grant(), 4096, &mut None, |effect| retirement.step_granted(256, effect));
        if let semio_framework_value::RetainedWorkPoll::Complete(receipt) = step { receipt.result.unwrap(); }
    }
    assert!(owner.is_none() && retirement.is_empty());
}
