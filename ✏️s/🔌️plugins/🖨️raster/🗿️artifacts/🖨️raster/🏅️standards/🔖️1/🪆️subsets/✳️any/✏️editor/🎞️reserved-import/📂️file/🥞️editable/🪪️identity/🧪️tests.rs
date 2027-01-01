//! 🧪️ Checks short-grant identity minting and separately owned keys.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

#[test]
fn original_photoshop_identity_keeps_matching_keys_in_separate_backing() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut work = PsdFileIdentityWork::default();
    let mut previous = None;
    for (kind, fixture) in [PsdFileIdentity::Layer, PsdFileIdentity::Image, PsdFileIdentity::Mask]
        .into_iter().zip(include_str!("🧫️identities.tsv").lines())
    {
        let (prefix, length) = fixture.split_once('\t').unwrap();
        let mut field = None;
        caller.work_turn(grant, 0, |cx| {
            assert!(!work.step(kind, &mut field, cx)?);
            Ok(())
        }).unwrap();
        assert!(field.is_none());
        for _ in 0..8 {
            if caller.work_turn(grant, 8, |cx| work.step(kind, &mut field, cx)).unwrap() {
                break;
            }
        }
        let minted = field.unwrap();
        assert_eq!(minted.len(), length.parse::<usize>().unwrap());
        let suffix = minted.strip_prefix(prefix).unwrap().strip_prefix('-').unwrap();
        assert_eq!(suffix.len(), 48);
        assert!(suffix.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')));
        assert_ne!(previous.as_deref(), Some(suffix));
        previous = Some(suffix.to_owned());
        let mut key = None;
        for _ in 0..8 {
            if caller.work_turn(grant, 8, |cx| work.step(PsdFileIdentity::Reference(&minted), &mut key, cx)).unwrap() {
                break;
            }
        }
        let key = key.unwrap();
        assert_eq!(key, minted);
        assert_ne!(key.as_ptr(), minted.as_ptr());
    }
}
