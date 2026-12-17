//! 🧪️ Exercises native namespace admission against the live TypeScript fence format on a private store.
use semio_framework_process_lease_transaction::{LeaseReadTransaction, NamespaceFenceError, require_namespace_open};
use std::io::{self,Write};
use std::path::Path;

fn name(result: Result<(),NamespaceFenceError>) -> &'static str {
    match result {
        Ok(()) => "open",
        Err(NamespaceFenceError::Pending) => "pending",
        Err(NamespaceFenceError::Changed) => "changed",
        Err(NamespaceFenceError::Invalid) => "invalid",
        Err(NamespaceFenceError::Unavailable) => "unavailable",
        Err(NamespaceFenceError::Cancelled) => "cancelled",
    }
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let control = Path::new(&args[0]);
    let partition = Path::new(&args[1]);
    let checked = name(require_namespace_open(control,partition,&|| false));
    if args.get(2).and_then(|mode| mode.to_str()) != Some("race") || checked != "open" {
        println!("{checked}");
        return;
    }
    println!("ready");
    io::stdout().flush().unwrap();
    let mut signal = String::new();
    io::stdin().read_line(&mut signal).unwrap();
    assert_eq!(signal,"go\n");
    let resource = format!("native-fixed-image:{}",partition.display());
    let guard = LeaseReadTransaction::try_existing(control,&resource,&|| false).unwrap();
    println!("{}", name(require_namespace_open(control,partition,&|| false)));
    drop(guard);
}
