//! 🌪️ Proves that many concurrent gate processes pass one shared ledger while a peer reclaims silent rows the way the TypeScript readers do.
use super::*;
use std::process::{Command, Stdio};

const ROOT: &str = "SEMIO_CAPACITY_STRESS_ROOT";
const QUIET_MILLISECONDS: u64 = 6000;

fn synthetic_host() -> Value {
    json!({"version":1,"atMs":clock(),"platform":"darwin","cores":64,"totalMegabytes":8192,
        "availableMegabytes":8000,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,
        "load":0,"openFiles":0,"openFilesMaximum":250000,"attachedImages":null})
}

/// 👷️ One admission as its own process; the parent test runs it through the exact test filter.
#[test]
fn stress_worker() {
    let Some(root)=std::env::var_os(ROOT).map(PathBuf::from) else { return; };
    let (gate,policy)=setup();
    let id=format!("pending-{}",std::process::id());
    let args=[OsString::from("--memory=3000"),OsString::from("--"),OsString::from("sleep"),OsString::from("0.3")];
    let prepared=request::prepare(&args,&root,&id,Some(OsStr::new("batch")),&policy).unwrap();
    let outcome=wait_exact(&root,&prepared,&gate,Ports {
        session:None,sample:&mut || Some(Sample{host:synthetic_host(),swapped_out_megabytes:None}),holder:&observe_holder,now:&clock,
        warden:&||Ok(None),cancelled:&||false,progress:&mut |_|{},deadline:Some(Instant::now()+Duration::from_secs(120)),
    });
    let result=outcome.map_err(|error|format!("admission {error:?}")).and_then(|grant|{
        let wire=grant.plan.wire().map_err(|error|format!("plan {error:?}"))?;
        grant.receipt.run(&wire,Minimum{memory:3000,cpu:1},prepared.command(),&gate.monitor().map_err(|error|format!("monitor {error:?}"))?,&observe_holder,&||None)
            .map_err(|error|format!("run {error:?}"))
    });
    match result {
        Ok(0)=>std::process::exit(0),
        Ok(code)=>{eprintln!("child exit {code}");std::process::exit(2)},
        Err(message)=>{eprintln!("{message}");std::process::exit(3)},
    }
}

fn reclaim(root: &Path, stop: &AtomicBool, anchor: &Path) -> Vec<String> {
    let tolerance=120_000u64;
    let mut removed=Vec::new();
    while !stop.load(Ordering::Acquire) {
        for entry in fs::read_dir(root.join("grants")).into_iter().flatten().flatten() {
            let path=entry.path();
            if path.extension().is_none_or(|extension|extension!="json"){continue;}
            let Some(row)=fs::read(&path).ok().and_then(|bytes|serde_json::from_slice::<Value>(&bytes).ok()) else {continue;};
            let boot=fs::read(anchor).ok().and_then(|bytes|serde_json::from_slice::<Value>(&bytes).ok()).and_then(|row|row["bootAtMs"].as_u64());
            if boot.zip(row["bootAtMs"].as_u64()).is_some_and(|(boot,grant)|boot.abs_diff(grant)>tolerance) && fs::remove_file(&path).is_ok(){removed.push(format!("grant {}",path.display()));}
        }
        for entry in fs::read_dir(root.join("queue")).into_iter().flatten().flatten() {
            let silent=entry.metadata().ok().and_then(|facts|facts.modified().ok()).and_then(|at|at.elapsed().ok())
                .is_some_and(|age|age.as_millis() as u64>QUIET_MILLISECONDS);
            if silent && fs::remove_file(entry.path()).is_ok(){removed.push(format!("waiter {}",entry.path().display()));}
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    removed
}

/// 🧪️ Waves of concurrent gate processes queue behind one booking while a stale boot anchor and a silent-row reclaimer try to evict them.
#[test]
fn many_concurrent_processes_pass_the_gate_while_a_peer_reclaims_silent_rows() {
    let root=Scratch::new("stress");
    let anchor=root.0.join("boot.json");
    fs::write(&anchor,br#"{"bootAtMs":1000000000000,"uptimeMs":115000}"#).unwrap();
    let stop=AtomicBool::new(false);
    let mut failures=Vec::new();
    let removed=std::thread::scope(|scope|{
        let reaper=scope.spawn(||reclaim(&root.0,&stop,&anchor));
        let wave:Vec<_>=(0..10).map(|_|Command::new(std::env::current_exe().unwrap())
            .args(["--exact","tests::stress::stress_worker","--nocapture","--test-threads=1"])
            .env(ROOT,&root.0).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap()).collect();
        for child in wave {
            let output=child.wait_with_output().unwrap();
            if !output.status.success(){failures.push(String::from_utf8_lossy(&output.stderr).into_owned());}
        }
        stop.store(true,Ordering::Release);
        reaper.join().unwrap()
    });
    assert!(failures.is_empty(),"{} of 10 gate processes failed ({} rows reclaimed: {:?}):\n{}",failures.len(),removed.len(),removed.iter().take(4).collect::<Vec<_>>(),failures.join("\n---\n"));
    assert!(removed.is_empty(),"a live row was reclaimed: {removed:?}");
    assert!(root.0.join("queue").read_dir().unwrap().next().is_none());
    assert!(root.0.join("grants").read_dir().unwrap().next().is_none());
}
