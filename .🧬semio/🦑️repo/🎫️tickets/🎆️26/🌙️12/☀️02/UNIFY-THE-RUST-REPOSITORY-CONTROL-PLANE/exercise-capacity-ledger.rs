//! 🎫 Exercises the native transaction across process boundaries.
use semio_framework_capacity_ledger::LedgerTransaction;
use std::{fs, io, path::Path};

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    let root = Path::new(&args[1]);
    let waiter = fs::read(&args[3])?;
    let grant = fs::read(&args[4])?;
    LedgerTransaction::initialize(root)?;
    if args[2] == "revise" { let mut line = String::new(); io::stdin().read_line(&mut line)?; }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut tx = loop {
        if let Some(tx) = LedgerTransaction::try_acquire(root)? { break tx; }
        if std::time::Instant::now() >= deadline { return Err(io::ErrorKind::TimedOut.into()); }
        std::thread::sleep(std::time::Duration::from_millis(2));
    };
    match args[2].to_str() {
        Some("queue") => tx.enqueue(&waiter),
        Some("admit") => tx.admit(&waiter, &grant),
        Some("revise") => { if tx.revise_grant(&waiter, &grant)? { Ok(()) } else { std::process::exit(3) } }
        Some("retire") if tx.retire(&grant)? => Ok(()),
        _ => Err(io::ErrorKind::InvalidInput.into()),
    }
}
