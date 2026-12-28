use super::*;
use serde_json::Value;

#[test]
fn scene_cache_reads_other_documents_while_a_missing_value_is_built() {
    let fixture: Value = serde_json::from_str(include_str!("scene-cache.json")).unwrap();
    let warm = fixture["warm"]["key"].as_str().unwrap();
    let warm_value = fixture["warm"]["value"].as_str().unwrap();
    let missing = fixture["missing"]["key"].as_str().unwrap();
    let new_value = fixture["missing"]["value"].as_str().unwrap();
    let cache = Mutex::new(vec![(warm, Arc::new(warm_value))]);
    let result = get_or_try_build(&cache, |key| *key == missing, || missing, || {
        let kept = cache.try_lock().expect("a different document can read the cache");
        assert_eq!(*kept[0].1, warm_value);
        Ok::<_, ()>(new_value)
    }).unwrap();
    assert_eq!(*result, new_value);
}

#[test]
fn scene_cache_keeps_a_concurrent_winner() {
    let fixture: Value = serde_json::from_str(include_str!("scene-cache.json")).unwrap();
    let race = &fixture["race"];
    let key = race["key"].as_str().unwrap();
    let winner = Arc::new(race["winner"].as_str().unwrap());
    let cache = Mutex::new(Vec::new());
    let result = get_or_try_build(&cache, |known| *known == key, || key, || {
        cache.try_lock().unwrap().push((key, winner.clone()));
        Ok::<_, ()>(race["newValue"].as_str().unwrap())
    }).unwrap();
    assert!(Arc::ptr_eq(&result, &winner));
}
