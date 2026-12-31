//! 🌳️ A cancelled supervised run leaves no process of a three-level tree behind.
use super::*;
use std::time::{Duration, Instant};

unsafe extern "C" { fn kill(process: i32, number: i32) -> i32; }

fn pids(file: &Path) -> Vec<i32> { fs::read_to_string(file).unwrap_or_default().lines().filter_map(|line| line.parse().ok()).collect() }

#[test]
fn a_cancelled_run_leaves_no_level_behind_whichever_ignores_the_signal() {
    let cases: Value = serde_json::from_str(include_str!("cancel-tree.json")).unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/cancel-tree.sh");
    let levels = number(&cases["levels"]) as usize;
    let (_, grace) = semio_framework_process_owned_child::termination_waits();
    let base = std::env::temp_dir().join(format!("rr-tree-{}-{}", std::process::id(), now()));
    for attached in [false, true] {
        for case in rows(&cases["cases"]) {
            let root = base.join(format!("{attached}-{}", number(&case["deaf"])));
            fs::create_dir_all(&root).unwrap();
            let file = root.join("pids");
            let run = Run::start_build(&root, &["tree".to_owned()], &|_| None).unwrap();
            let mut command = std::process::Command::new("sh");
            command.arg(&script).args(["1", &number(&case["deaf"]).to_string()]).arg(&file);
            let began = Instant::now();
            run.supervise_attached(&mut command, Attached { stdin: attached, stdout: false, stderr: false }, &|| (pids(&file).len() == levels || began.elapsed() > Duration::from_secs(10)).then_some(15)).unwrap();
            let took = began.elapsed();
            let tree = pids(&file);
            std::thread::sleep(Duration::from_millis(200));
            let left: Vec<i32> = tree.iter().copied().filter(|pid| unsafe { kill(*pid, 0) } == 0).collect();
            for pid in &left { unsafe { kill(*pid, 9) }; }
            assert_eq!(tree.len(), levels, "{case} attached={attached}");
            assert!(left.is_empty(), "{case} attached={attached}: {left:?}");
            assert_eq!(took >= grace, case["needsKill"] == true, "{case} attached={attached}: {took:?}");
        }
    }
    fs::remove_dir_all(base).unwrap();
}
