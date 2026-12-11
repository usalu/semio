//! 🧪️ Verifies the owned child result and cancellation without cleaning a workspace.
use super::{run_controlled, run_with_stdout_controlled};
use std::process::Command;

#[test]
fn controlled_child_keeps_exit_and_output() {
    let mut command = Command::new(std::env::current_exe().expect("test executable"));
    command.arg("--help");
    let mut output = Vec::new();
    let code = run_with_stdout_controlled(command, None, &mut output, Some(&|| false));
    assert_eq!(code, 0);
    assert!(!output.is_empty());
}

#[test]
fn controlled_child_stops_before_spawn() {
    let command = Command::new("no-such-cleanup-child");
    assert_eq!(run_controlled(command, &|| true), 130);
}

#[test]
fn controlled_child_wait_fixture() {
    if std::env::var_os("SEMIO_CLEAN_TEST_WAIT").is_some() {
        use std::io::Write;
        println!("cleanup-child-ready");
        std::io::stdout().flush().unwrap();
        std::thread::sleep(std::time::Duration::from_secs(30));
    }
}

#[test]
fn controlled_child_cancels_after_output_and_joins() {
    use std::io::{self, Write};
    use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
    struct Witness(Arc<AtomicBool>, Vec<u8>);
    impl Write for Witness {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.1.extend_from_slice(bytes);
            if self.1.windows(b"cleanup-child-ready".len()).any(|part| part == b"cleanup-child-ready") { self.0.store(true, Ordering::SeqCst); }
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }
    let seen = Arc::new(AtomicBool::new(false));
    let mut command = Command::new(std::env::current_exe().expect("test executable"));
    command.args(["--exact", "repo_cli::owned_child::controlled_cleanup_tests::controlled_child_wait_fixture", "--nocapture"]).env("SEMIO_CLEAN_TEST_WAIT", "1");
    let output = Witness(seen.clone(), Vec::new());
    let cancelled = || seen.load(Ordering::SeqCst);
    let code = run_with_stdout_controlled(command, None, output, Some(&cancelled));
    assert!(seen.load(Ordering::SeqCst));
    assert_eq!(code, 130);
}
