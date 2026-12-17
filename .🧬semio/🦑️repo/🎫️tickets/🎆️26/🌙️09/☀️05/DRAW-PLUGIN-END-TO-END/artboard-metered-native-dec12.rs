/** 🧪 Verifies source-bound, low-turn artboards against an independent neutral oracle. */
#[semio_framework_async_macros::async_test]
async fn artboard_metered_cases_complete_with_sixteen_work() {
    use crate::artboard_work::ArtboardWork;
    use semio_framework_job::OriginalRetirementPump;
    let path = std::env::var("DRAW_ARTBOARD_METERED_CASES").unwrap();
    let cases: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    for (index, case) in cases["cases"].as_array().unwrap().iter().enumerate() {
        let mut source = source(case).await;
        let read = source.snapshot_read().unwrap();
        let other_read = source.snapshot_read().unwrap();
        let pump = OriginalRetirementPump::new();
        let mut turn = pump.turn(4_000_000, u64::MAX, || Some(0), TEST_GRANT).unwrap();
        let (mut owner, birth) = turn.with_effect(|effect| {
            let mut denied = effect.nested_within(TEST_GRANT, 0);
            assert!(ArtboardWork::new(&read, &mut denied).unwrap().is_none());
            assert_eq!(denied.performed_work(), 0);
            ArtboardWork::new(&read, effect).unwrap().unwrap()
        }).unwrap().unwrap();
        assert_eq!(birth, 1);
        let (refused, _) = turn.with_effect(|effect| owner.step(&other_read, effect).is_err()).unwrap().unwrap();
        assert!(refused, "separate lease was admitted");
        let other = OriginalRetirementPump::new();
        let mut foreign_turn = other.turn(4_000_000, u64::MAX, || Some(0), TEST_GRANT).unwrap();
        let (refused, _) = foreign_turn.with_effect(|effect| owner.step(&read, effect).is_err()).unwrap().unwrap();
        assert!(refused, "foreign source was admitted");
        let mut total = 0;
        let mut turns = 0;
        for _ in 0..10_000 {
            let (progress, work) = turn.with_effect(|effect| {
                let mut granted = effect.nested_within(TEST_GRANT, 16);
                owner.step(&read, &mut granted).unwrap()
            }).unwrap().unwrap();
            assert!((1..=16).contains(&work) && progress.fits(TEST_GRANT));
            total += work;
            turns += 1;
            if owner.done() { break; }
        }
        let dimensions = owner.dimensions().unwrap();
        let expected = case["expected"].as_array().unwrap();
        for axis in 0..2 {
            assert!((dimensions[axis]-expected[axis].as_f64().unwrap()).abs()<1e-8, "{} axis {}: {:?}", case["name"], axis, dimensions);
        }
        println!("{} {:?}, {} Work in {} turns", case["name"], dimensions, total, turns);
        drop(owner);
        drop(other_read);
        drop(read);
        finish(790080 + index as u32, &mut source);
    }
}
