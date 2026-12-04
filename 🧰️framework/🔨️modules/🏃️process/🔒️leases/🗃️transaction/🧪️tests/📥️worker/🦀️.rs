//! 🧪️ Keeps a real reader alive so an independent process can verify contention and release.

use semio_framework_process_lease_transaction::{database_path, LeaseReadTransaction, LeaseWriteTransaction, QueueRegistration};
use std::io::{BufRead, Write};
use std::path::PathBuf;

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("missing database")?);
    let resource = args.next().and_then(|value| value.into_string().ok()).ok_or("missing resource")?;
    let directory = path.parent().ok_or("missing lease directory")?;
    if database_path(directory, &resource).map_err(|error| format!("{error:?}"))? != path {
        return Err("invalid resource path".into());
    }
    let mode = args.next();
    if args.next().is_some() { return Err("extra argument".into()); }
    if mode.as_deref() == Some(std::ffi::OsStr::new("--write")) {
        let held = LeaseWriteTransaction::try_acquire(directory,&resource,&|| false).map_err(|error|format!("{error:?}"))?;
        writeln!(std::io::stdout(), "held").and_then(|()| std::io::stdout().flush()).map_err(|e| e.to_string())?;
        std::io::stdin().lock().read_line(&mut String::new()).map_err(|e| e.to_string())?;
        return held.original().then_some(()).ok_or_else(||"changed".into());
    }
    if mode.as_deref() == Some(std::ffi::OsStr::new("--register")) {
        let registration = QueueRegistration::try_publish_reader(directory, &resource, "interop", &|| false).map_err(|error| format!("{error:?}"))?;
        writeln!(std::io::stdout(), "queued {}", registration.ticket().name()).and_then(|()| std::io::stdout().flush()).map_err(|e| e.to_string())?;
        std::io::stdin().lock().read_line(&mut String::new()).map_err(|e| e.to_string())?;
        return registration.close().map_err(|error| format!("{error:?}"));
    }
    if mode.as_deref() == Some(std::ffi::OsStr::new("--queued-read")) {
        let mut registration = QueueRegistration::try_publish_reader(directory, &resource, "interop", &|| false).map_err(|error| format!("{error:?}"))?;
        writeln!(std::io::stdout(), "queued {}", registration.ticket().name()).and_then(|()| std::io::stdout().flush()).map_err(|e| e.to_string())?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
        while registration.try_grant(&|| std::time::Instant::now() >= deadline).map_err(|e| format!("{e:?}"))?.is_none() {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        writeln!(std::io::stdout(), "held").and_then(|()| std::io::stdout().flush()).map_err(|e| e.to_string())?;
        std::io::stdin().lock().read_line(&mut String::new()).map_err(|e| e.to_string())?;
        return registration.close().map_err(|error| format!("{error:?}"));
    }
    if mode.is_some() { return Err("unknown mode".into()); }
    let _held = LeaseReadTransaction::try_existing(directory, &resource, &|| false).map_err(|error| format!("{error:?}"))?;
    writeln!(std::io::stdout(), "held").and_then(|()| std::io::stdout().flush()).map_err(|e| e.to_string())?;
    std::io::stdin().lock().read_line(&mut String::new()).map_err(|e| e.to_string())?;
    Ok(())
}
