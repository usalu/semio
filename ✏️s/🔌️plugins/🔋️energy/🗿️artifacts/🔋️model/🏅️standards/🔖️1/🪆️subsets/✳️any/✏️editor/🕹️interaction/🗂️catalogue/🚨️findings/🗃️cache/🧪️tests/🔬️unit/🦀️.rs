//! 🧪️ Cache laws: one computation per revision key, none without a key, and the same answers as the uncached
//! functions.

use super::*;

fn key(document: &str, revision: u8, generation: u64) -> RevisionKey {
    RevisionKey { document: document.into(), revision: [revision; 32], generation, instance: 0 }
}

#[test]
fn a_revision_is_computed_once_and_a_changed_key_again() {
    let cache: Recent<RevisionKey, u32> = Recent::new();
    let computed = std::cell::Cell::new(0);
    let get = |key: Option<RevisionKey>| {
        cache.get(key, || {
            computed.set(computed.get() + 1);
            computed.get()
        })
    };
    let first = get(Some(key("a", 1, 0)));
    assert!(Arc::ptr_eq(&first, &get(Some(key("a", 1, 0)))));
    for changed in [key("b", 1, 0), key("a", 2, 0), key("a", 1, 1)] {
        assert!(!Arc::ptr_eq(&first, &get(Some(changed))));
    }
    assert_eq!(computed.get(), 4);
    assert!(Arc::ptr_eq(&first, &get(Some(key("a", 1, 0)))), "four entries are kept");
    get(Some(key("c", 1, 0)));
    get(Some(key("b", 1, 0)));
    assert_eq!(computed.get(), 5, "the least recently used entry left first");
    get(None);
    get(None);
    assert_eq!(computed.get(), 7);
}

#[test]
fn cached_answers_equal_the_uncached_ones_and_follow_the_run() {
    let mut model = crate::examples::demo::model();
    model.zones[0].multiplier = 2;
    let snapshot = EnergyModelSnapshot::from_model(&model).expect("admissible fixture model");
    let view = snapshot.model.read();
    let key = key("cached answers", 1, 0);
    let problems = problems_for(Some(&key), &view);
    assert_eq!(*problems, problems::problems(&view));
    assert!(Arc::ptr_eq(&problems, &problems_for(Some(&key), &view)));
    for locale in [Locale::En, Locale::De] {
        let listed = model_listing(Some(&key), &snapshot, 512, locale);
        assert_eq!(*listed, *model_listing(None, &snapshot, 512, locale));
        assert!(Arc::ptr_eq(&listed, &model_listing(Some(&key), &snapshot, 512, locale)));
    }
    assert_ne!(model_listing(Some(&key), &snapshot, 512, Locale::En), model_listing(Some(&key), &snapshot, 512, Locale::De));
    let outputs = vec!["Zone Foo".to_string()];
    let run = run_listing(Some(&key), &snapshot, &[], &outputs, false, 512, Locale::En);
    assert!(Arc::ptr_eq(&run, &run_listing(Some(&key), &snapshot, &[], &outputs, false, 512, Locale::En)));
    assert_eq!(run_listing(Some(&key), &snapshot, &[], &outputs, true, 512, Locale::En).count, run.count + 1);
}
