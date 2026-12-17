//! 🧪️ Launches only disposable test supervisors and tests the actual handoff pipes.

use super::*;
use super::super as native_supervisor;

fn executable() -> Command { Command::new(std::env::current_exe().unwrap()) }

fn service() -> Command {
    let mut service = executable();
    service.arg("--exact").arg(native_supervisor::tests::child_test_name())
        .env("SEMIO_TEST_SERVE_CUSTODY_CHILD", "1")
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    service
}

fn test_name(test: &str) -> String {
    let (_, module) = module_path!().split_once("::").unwrap();
    format!("{module}::{test}")
}

#[test]
fn disposable_detached_supervisor() {
    let Ok(mode) = std::env::var("SEMIO_TEST_SERVE_INGRESS_CASE") else { return; };
    let root = std::path::PathBuf::from(std::env::var_os("SEMIO_TEST_SERVE_INGRESS_ROOT").unwrap());
    #[cfg(unix)]
    {
        unsafe extern "C" { fn getsid(pid: i32) -> i32; }
        assert_eq!(unsafe { getsid(0) }, std::process::id() as i32);
    }
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut output = io::stderr().lock();
    match mode.as_str() {
        "unresponsive" => std::thread::sleep(Duration::from_secs(8)),
        "oversized" => output.write_all(&vec![b'x'; 800]).unwrap(),
        "forged-birth" => {
            let offer: Offer = read_frame(&mut input).unwrap();
            let mut supervisor: Birth = sample(u64::from(std::process::id())).unwrap().into();
            supervisor.start_ms += 1;
            write_frame(&mut output, &Proof { offer, supervisor }).unwrap();
            assert!(read_frame::<Proof>(&mut input).is_err());
        }
        "foreign-name" => {
            assert!(adopt::<()>("another-name", service(), input, output, |_| panic!("foreign launch committed")).is_err());
        }
        "foreign-command" => {
            let mut changed = service();
            changed.arg("changed-argument");
            assert!(adopt::<()>("ingress", changed, input, output, |_| panic!("foreign command committed")).is_err());
        }
        "cancel-before-grant" => {
            let offer: Offer = read_frame(&mut input).unwrap();
            let supervisor = sample(u64::from(std::process::id())).unwrap().into();
            let proof = Proof { offer, supervisor };
            std::fs::write(root.join("ready-to-cancel"), []).unwrap();
            write_frame(&mut output, &proof).unwrap();
            assert!(read_frame::<Proof>(&mut input).is_err());
        }
        _ => {
            adopt("ingress", service(), input, output, |service| {
                native_supervisor::run_journaled(&root.join("ingress"), "ingress", service, &||None, None, |_| Ok(()))?;
                Ok(())
            }).unwrap();
        }
    }
}

#[test]
fn detached_ingress_requires_an_exact_live_grant() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/start-custody.json")).unwrap();
    let mut outcomes = Vec::new();
    let mut proof = None;
    for row in fixture["ingress"].as_array().unwrap() {
        let mode = row["mode"].as_str().unwrap();
        let scratch = native_supervisor::tests::Scratch::new();
        let mut command = executable();
        command.arg("--exact").arg(test_name("disposable_detached_supervisor"))
            .env("SEMIO_TEST_SERVE_INGRESS_CASE", mode)
            .env("SEMIO_TEST_SERVE_INGRESS_ROOT", &scratch.0);
        let timeout = Duration::from_millis(if mode == "unresponsive" { 500 } else { 5000 });
        let result = launch("ingress", &service(), command, timeout, &|| mode == "preempt" || scratch.0.join("ready-to-cancel").exists());
        let outcome = match result {
            Ok((mut child, admitted)) => {
                let pid = child.id();
                assert_eq!(admitted.supervisor.pid, u64::from(pid));
                assert_eq!(admitted.offer.parent.pid, u64::from(std::process::id()));
                proof = Some(admitted);
                assert!(child.wait().unwrap().success());
                let custody = std::fs::read(scratch.0.join("ingress").join("custody.json")).unwrap();
                let custody: Value = serde_json::from_slice(&custody).unwrap();
                assert_eq!(custody["supervisor"]["pid"], pid);
                "granted"
            }
            Err(error) => match error.kind() {
                io::ErrorKind::UnexpectedEof => "eof",
                io::ErrorKind::PermissionDenied => "refused",
                io::ErrorKind::InvalidData => "malformed",
                io::ErrorKind::TimedOut => "timeout",
                io::ErrorKind::Interrupted => "cancelled",
                _ => panic!("{mode}: {error}"),
            },
        };
        let observed = serde_json::json!({"mode":mode,"outcome":outcome,"serviceJournal":scratch.0.join("ingress").join("events.jsonl").is_file()});
        assert_eq!(&observed, row);
        outcomes.push(observed);
    }
    if let Some(path) = std::env::var_os("SEMIO_TEST_SERVE_INGRESS_PROOF") {
        std::fs::write(path, serde_json::to_vec(&serde_json::json!({"proof":proof,"outcomes":outcomes,"command":command_fields(&service()).unwrap()})).unwrap()).unwrap();
    }
}
