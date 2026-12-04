#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🛡️memory/🦀️.rs"]
mod memory;

fn main() {
    use std::{io::{self,Write},path::Path,sync::mpsc,time::{Duration,Instant}};
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [flag,section,store,now,origin,local] = args.as_slice() {
        if flag=="--read-fleet" && section=="memory" {
            let Ok(now) = now.parse::<u64>() else { std::process::exit(2) };
            let (send, receive) = mpsc::channel();
            let schema:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json")).unwrap();
            let readers=&schema["definitions"]["Policy"]["const"]["readers"];
            let maximum=readers["maximumMemoryRecordBytes"].as_u64().unwrap();
            let deadline = Instant::now()+Duration::from_millis(readers["timeoutMilliseconds"].as_u64().unwrap());
            std::thread::spawn(move || {
                std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
                std::process::exit(124);
            });
            let (store,origin,local) = (store.clone(),origin.clone(),local.clone());
            std::thread::spawn(move || {
                if let Err(failure)=memory::collect(Path::new(&store),now,(!origin.is_empty()).then_some(origin),(!local.is_empty()).then_some(local),maximum,deadline,send){
                    eprintln!("{failure}");
                }
            });
            let mut stdout=io::stdout().lock();
            for frame in receive {
                if writeln!(stdout,"{frame}").and_then(|_|stdout.flush()).is_err(){std::process::exit(1);}
                if frame["type"]=="complete"{std::process::exit(if frame["complete"]==true {0}else{1});}
            }
            std::process::exit(1);
        }
    }
    let Some(worker) = std::env::var_os("SEMIO_TEST_FLEET_COLLECTION_WORKER") else { std::process::exit(2); };
    let mut command = std::process::Command::new(worker);
    command.args(&args);
    #[cfg(unix)] {
        use std::os::unix::process::CommandExt;
        eprintln!("{}",command.exec());
        std::process::exit(1);
    }
    #[cfg(not(unix))]
    std::process::exit(command.status().ok().and_then(|status|status.code()).unwrap_or(1));
}
