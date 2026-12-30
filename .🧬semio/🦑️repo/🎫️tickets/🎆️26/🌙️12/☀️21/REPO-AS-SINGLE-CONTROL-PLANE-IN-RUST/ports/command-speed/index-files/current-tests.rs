//! 🧪️ Which source answers, and that rows reach the reader before the source is done.

use super::*;

fn write(root: &Path, path: &str) {
    let path = root.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "x").unwrap();
}

fn rows(codebase: &Codebase, interim: bool, mut also: impl FnMut()) -> (Route, Vec<String>, Vec<String>, bool) {
    let (mut old, mut current, mut stale) = (Vec::new(), Vec::new(), false);
    let answered = codebase.visit_current(true, false, true, interim, &|| true, &|_| true, &mut |found| {
        match found {
            Found::Stale(_) => stale = true,
            Found::Old(path, _) if !path.starts_with("fill/") => old.push(path.to_owned()),
            Found::Row(path, _) if !path.starts_with("fill/") => current.push(path.to_owned()),
            Found::Old(..) | Found::Row(..) => {}
        }
        also();
        true
    });
    (answered.unwrap().route, old, current, stale)
}

fn age(codebase: &Codebase, seconds: u64) {
    let mut last = codebase.last_listing().unwrap();
    last.at = last.at.saturating_sub(seconds);
    write_proven(&codebase.cached(&LAST), &serde_json::to_vec(&last).unwrap());
}

#[test]
fn the_route_follows_the_state_of_the_index_and_rows_arrive_before_the_walk_ends() {
    let root = std::env::temp_dir().canonicalize().expect("temporary folder").join(format!("semio-repo-current-rows-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for path in ["a.ts", "m.ts", "zzz/early.ts"] { write(&root, path); }
    let codebase = Codebase::new(&root);
    let mut once = false;
    let (route, _, current, _) = rows(&codebase, false, || if !std::mem::replace(&mut once, true) { write(&root, "zzz/late.ts") });
    assert_eq!(route, Route::Walk, "no index yet");
    assert_eq!(current, ["a.ts", "m.ts", "zzz/early.ts", "zzz/late.ts"], "a file made at the first row is still found");
    assert!(codebase.claim_refresh() && !codebase.claim_refresh());
    codebase.refresh_index().unwrap();
    let (_, old, piped, stale) = rows(&codebase, false, || {});
    assert!(old.is_empty() && !stale, "machine output holds only current rows");
    assert_eq!(piped, current, "whichever source answered first");
    for seconds in [0, 2 * TRUSTED_SECONDS] {
        age(&codebase, seconds);
        let (route, _, small, stale) = rows(&codebase, true, || {});
        assert!(route == Route::Walk && !stale, "a small tree is walked: {route:?}");
        assert_eq!(small, current);
    }
    for folder in 0..INDEXED_FOLDERS { write(&root, &format!("fill/{folder}/x.ts")); }
    codebase.refresh_index().unwrap();
    let (route, _, indexed, _) = rows(&codebase, true, || {});
    assert!(matches!(route, Route::Index(_)), "a large tree is answered by the index: {route:?}");
    assert_eq!(indexed, current);
    age(&codebase, 2 * TRUSTED_SECONDS);
    assert_eq!(rows(&codebase, false, || {}).0, Route::Walk, "a reader that cannot take corrections gets the walk");
    std::fs::remove_file(root.join("m.ts")).unwrap();
    write(&root, "n.ts");
    let (route, old, current, stale) = rows(&codebase, true, || {});
    assert!(matches!(route, Route::Index(_)) && stale, "{route:?}");
    assert_eq!(old, ["a.ts", "m.ts", "zzz/early.ts", "zzz/late.ts"]);
    assert_eq!(current, ["a.ts", "n.ts", "zzz/early.ts", "zzz/late.ts"]);
    std::fs::write(root.join(".gitignore"), "n.ts\n").unwrap();
    let (route, _, current, _) = rows(&codebase, false, || {});
    assert_eq!((route, current.len()), (Route::Walk, 3), "other rules, no usable index");
    let _ = std::fs::remove_dir_all(&root);
}

fn median(mut run: impl FnMut() -> usize) -> (u128, usize) {
    let mut rows = 0;
    let mut times: Vec<u128> = (0..5).map(|_| { let start = Instant::now(); rows = run(); start.elapsed().as_micros() }).collect();
    times.sort_unstable();
    (times[2], rows)
}

#[test]
#[ignore = "measurement: ports/command-speed/measure-index.sh"]
fn walk_against_index() {
    let started = Instant::now();
    let base = std::env::temp_dir().canonicalize().expect("temporary folder").join(format!("semio-walk-against-index-{}", std::process::id()));
    println!("folders files walk_us ordered_walk_us index_cold_us index_warm_us mode");
    for folders in [200usize, 1000, 5000] {
        assert!(started.elapsed() < Duration::from_secs(45), "stopped before {folders} folders: the minute is nearly used up");
        let root = base.join(folders.to_string());
        let groups = folders / 20;
        for group in 0..groups { std::fs::create_dir_all(root.join(format!("g{group}"))).unwrap(); }
        for folder in 0..folders - groups {
            for file in 0..4 { write(&root, &format!("g{}/f{folder}/{file}.ts", folder % groups)); }
        }
        std::thread::sleep(Duration::from_secs(2));
        let codebase = Codebase::new(&root);
        let walk = |ordered: bool| {
            let mut rows = 0;
            assert!(codebase.walk_rows(true, false, ordered, &mut || true, &mut |_, _| { rows += 1; true }));
            rows
        };
        let mut mode = None;
        let mut indexed = || {
            let mut rows = 0;
            let listed = codebase.listing(&|_| true).unwrap();
            mode = Some(listed.mode());
            codebase.emit(&listed, true, false, &|| true, &mut |_| { rows += 1; true }).unwrap();
            rows
        };
        let (walked, files) = median(|| walk(false));
        let (ordered, _) = median(|| walk(true));
        let start = Instant::now();
        assert_eq!(indexed(), files, "both list the same files");
        let cold = start.elapsed().as_micros();
        let (warm, _) = median(&mut indexed);
        println!("{folders} {files} {walked} {ordered} {cold} {warm} {:?}", mode.unwrap());
    }
    let _ = std::fs::remove_dir_all(&base);
}
