//! 🧪️ Emits controlled streams and activity from one real installer-probe child.

use std::{env, fs, io::{self, Write}, path::PathBuf, process::{self, Command}, thread, time::{Duration, SystemTime, UNIX_EPOCH}};

fn main() -> io::Result<()> {
    let mode = env::var("SEMIO_INSTALL_PROOF_CASE").unwrap();
    let marker = PathBuf::from(env::var_os("SEMIO_INSTALL_PROOF_MARKER").unwrap());
    if env::args().nth(1).as_deref() == Some("grandchild") {
        fs::write(marker.with_extension("grandchild"), process::id().to_string())?;
        thread::sleep(Duration::from_secs(30));
        return Ok(());
    }
    let challenge = env::args().last().unwrap();
    assert!(challenge.len() == 32 && challenge.bytes().all(|byte| byte.is_ascii_hexdigit()));
    assert_eq!(env::args().nth(1).as_deref(), Some("tools"));
    fs::write(marker.with_extension("clock"), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis().to_string())?;
    fs::write(marker.with_extension("wire"), env::var("SEMIO_SCRIPT_PROCESS_INVOCATION").unwrap())?;
    match mode.as_str() {
        "warning" => { print!("{challenge}"); eprintln!("installer probe diagnostic"); }
        "stderr-only" => eprint!("{challenge}"),
        "nonzero" => { print!("{challenge}"); io::stdout().flush()?; process::exit(7); }
        "invalid-utf8" => { print!("{challenge}"); io::stderr().write_all(&[0xff])?; }
        "byte-limit" => { print!("{}", "s".repeat(2048)); eprint!("{}", "e".repeat(2049)); }
        "line-limit" => { print!("{}", "s\n".repeat(8)); eprint!("{}", "e\n".repeat(9)); }
        "cancel" | "deadline" => {
            let mut child = Command::new(env::current_exe()?).arg("grandchild").spawn()?;
            fs::write(&marker, process::id().to_string())?;
            child.wait()?;
        }
        _ => panic!("closed installer probe case required"),
    }
    Ok(())
}
