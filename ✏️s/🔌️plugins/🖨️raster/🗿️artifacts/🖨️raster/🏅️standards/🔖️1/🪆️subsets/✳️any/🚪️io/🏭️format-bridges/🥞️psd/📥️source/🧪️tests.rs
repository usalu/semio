//! 🧪️ Owned select-and-return cases for native Photoshop files.
use super::*;
use semio_framework_value::retained_clone::RetainedCloneGrant;

#[path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_depth: 4, ..Default::default() }
}

#[test]
fn psd_plane_source_routes_the_original_bytes_with_no_copy() {
    for (bytes, count) in [
        (&include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd")[..], 4),
        (&include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/psb-rgb16-zip-composite.psb")[..], 0),
    ] {
        let bytes = bytes.to_vec();
        let pointer = bytes.as_ptr();
        let mut reader = RasterPsdSourceWork::new(bytes, 4096);
        for _ in 0..64 {
            if reader.layer_count().is_some() { break; }
            let count_before = reader.layer_count();
            let short = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() };
            assert_eq!(original_effect::with_effect(short, 1, &mut None, |effect| reader.advance(effect)).unwrap().copied_items, 0);
            assert_eq!(reader.layer_count(), count_before);
            assert_eq!(reader.source().as_ptr(), pointer);
            original_effect::with_effect(grant(), 1, &mut None, |effect| reader.advance(effect)).unwrap();
        }
        assert_eq!(reader.layer_count(), Some(count));
        assert!(original_effect::with_effect(grant(), 0, &mut None, |effect| reader.take(effect)).unwrap().is_none());
        let (source, _) = original_effect::with_effect(grant(), 1, &mut None, |effect| reader.take(effect)).unwrap().unwrap();
        match source {
            RasterPsdSource::Composite(bytes) => {
                assert_eq!(count,0);
                assert_eq!(bytes.as_ptr(),pointer);
            }
            RasterPsdSource::Editable { source, records } => {
                assert_eq!(records,count);
                assert_eq!(source.bytes().as_ptr(),pointer);
                assert!(source.editable_layer_source_ready());
            }
        }
        assert!(original_effect::with_effect(grant(), 1, &mut None, |effect| reader.take(effect)).is_err());
    }
}

#[test]
fn psd_plane_source_keeps_invalid_and_cancelled_input_with_its_owner() {
    let bad = b"8BPS\0\x01".to_vec();
    let pointer = bad.as_ptr();
    let mut reader = RasterPsdSourceWork::new(bad, 4096);
    assert!(matches!(original_effect::with_effect(grant(), 1, &mut None, |effect| reader.advance(effect)), Err(RasterPsdSourceError::Codec(_))));
    assert_eq!(reader.source().as_ptr(), pointer);
    assert!(reader.layer_count().is_none());
    assert!(original_effect::with_effect(grant(), 1, &mut None, |effect| reader.take(effect)).is_err());

    let mut pending = RasterPsdSourceWork::new(include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd").to_vec(),4096);
    original_effect::with_effect(grant(),1,&mut None,|effect|pending.advance(effect)).unwrap();
    let pointer = pending.source().as_ptr();
    pending.cancel();
    assert!(matches!(original_effect::with_effect(grant(),1,&mut None,|effect|pending.advance(effect)),Err(RasterPsdSourceError::Stopped)));
    assert_eq!(pending.source().as_ptr(),pointer);
}
