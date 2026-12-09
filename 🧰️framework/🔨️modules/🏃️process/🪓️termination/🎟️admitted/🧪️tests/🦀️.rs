//! 🧪️ Observes the same spawned child and descendant across retained outcomes.
use super::*;
use std::{path::Path, time::{Duration, Instant}};

fn fixture(mode: &str, marker: &Path) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    let test = format!("{}::owned_tree_fixture", module_path!().split_once("::").map_or(module_path!(), |(_, path)| path));
    command.args(["--exact", &test])
        .env("SEMIO_NATIVE_ADMITTED_TEST_MODE", mode)
        .env("SEMIO_NATIVE_ADMITTED_TEST_MARKER", marker);
    command
}

#[test]
fn owned_tree_fixture() {
    let Ok(mode) = std::env::var("SEMIO_NATIVE_ADMITTED_TEST_MODE") else { return; };
    let marker = std::path::PathBuf::from(std::env::var_os("SEMIO_NATIVE_ADMITTED_TEST_MARKER").unwrap());
    if mode == "leaf" {
        let address = std::env::var("SEMIO_NATIVE_ADMITTED_TEST_LISTENER").unwrap();
        let socket = std::net::TcpStream::connect(address).unwrap();
        std::fs::write(marker.with_extension("tmp"), std::process::id().to_string()).unwrap();
        std::fs::rename(marker.with_extension("tmp"), &marker).unwrap();
        std::thread::sleep(Duration::from_secs(30));
        drop(socket);
        return;
    }
    let _leaf = fixture("leaf", &marker).spawn().unwrap();
    if mode == "exit" {
        let deadline = Instant::now() + Duration::from_secs(8);
        while !marker.is_file() {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
        std::process::exit(7);
    }
    std::thread::sleep(Duration::from_secs(30));
}

#[test]
fn admitted_stops_real_descendants_before_returning() {
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = artifacts.join(format!("held-child-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    let _scratch = Scratch(home.clone());
    for (mode, stop, expected) in [
        ("cancel", Some(Stop::Interrupt), Settlement::Stopped(Stop::Interrupt)),
        ("preempt", Some(Stop::Preempted), Settlement::Stopped(Stop::Preempted)),
        ("exit", None, Settlement::Exited(7)),
    ] {
        let marker = home.join(mode);
        let deadline = Instant::now() + Duration::from_secs(8);
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut command = fixture(mode, &marker);
        command.env("SEMIO_NATIVE_ADMITTED_TEST_LISTENER", listener.local_addr().unwrap().to_string());
        let outcome = run_admitted(command, &|| {
            if marker.is_file() { return stop; }
            (Instant::now() > deadline).then_some(Stop::Terminate)
        }).unwrap();
        assert_eq!(outcome, expected);
        let observed = std::fs::read_to_string(&marker).unwrap().parse::<i32>().unwrap();
        assert!(observed > 1);
        listener.set_nonblocking(true).unwrap();
        let (mut connection, _) = listener.accept().unwrap();
        connection.set_nonblocking(false).unwrap();
        connection.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let read = std::io::Read::read(&mut connection, &mut [0]);
        let closed = matches!(read, Ok(0)) || read.as_ref().is_err_and(|error| matches!(
            error.kind(), std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
        ));
        assert!(closed, "descendant {observed} retained the connection: {read:?}");
        #[cfg(unix)]
        {
            unsafe extern "C" { fn kill(pid: i32, signal: i32) -> i32; }
            let remaining = Instant::now() + Duration::from_secs(3);
            while unsafe { kill(observed, 0) } == 0 && Instant::now() < remaining {
                std::thread::sleep(Duration::from_millis(10));
            }
            assert_ne!(unsafe { kill(observed, 0) }, 0, "descendant {observed} still holds custody");
        }
    }
}

#[test]
fn preemption_is_the_terminal_reason_even_after_an_interrupt() {
    assert_eq!(latest_stop(Some(Stop::Interrupt), Some(Stop::Preempted)), Some(Stop::Preempted));
    assert_eq!(latest_stop(Some(Stop::Preempted), Some(Stop::Interrupt)), Some(Stop::Preempted));
}
