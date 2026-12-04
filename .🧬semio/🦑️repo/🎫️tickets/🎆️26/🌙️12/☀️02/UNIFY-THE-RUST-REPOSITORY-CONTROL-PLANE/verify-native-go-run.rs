use semio_framework_repo_library_build_unit_exec::engine::{self,RunMode,RunOptions};
use serde_json::Value;
use std::{collections::BTreeMap,path::Path,process::Command,sync::atomic::{AtomicUsize,Ordering}};

fn main() -> Result<(), i32> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let base=Path::new(&args[0]);
    let executable=&args[1];
    let request:Value=serde_json::from_slice(&std::fs::read(&args[2]).map_err(|_|2)?).map_err(|_|2)?;
    let names=request["files"].as_array().unwrap().iter().map(|name|name.as_str().unwrap().to_owned()).collect();
    let active=AtomicUsize::new(0);
    let peak=AtomicUsize::new(0);
    let count=AtomicUsize::new(0);
    let runner=|cwd:&Path,argv:&[String],environment:&BTreeMap<&str,&str>,expected:&str|{
        let live=active.fetch_add(1,Ordering::SeqCst)+1;
        peak.fetch_max(live,Ordering::SeqCst);
        count.fetch_add(1,Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(25));
        let result=(||{
            let version=Command::new(executable).arg("version").output().map_err(|_|2)?;
            assert_eq!(String::from_utf8_lossy(&version.stdout).trim(),expected);
            let output=Command::new(executable).args(argv).current_dir(cwd).envs(environment).output().map_err(|_|2)?;
            let mut bytes=output.stdout;
            bytes.extend(output.stderr);
            Ok((output.status.success(),String::from_utf8_lossy(&bytes).into_owned()))
        })();
        active.fetch_sub(1,Ordering::SeqCst);
        result
    };
    let options=RunOptions{only:Vec::new(),receipts:Some("n"),file:None,json:true,concurrency:args[3].parse().unwrap()};
    let result=engine::run(base,&base.join("s"),names,options,RunMode::Go{context:&request,runner:&runner},"en",&||false,&mut |_|{})?;
    eprintln!("{} {}",peak.load(Ordering::SeqCst),count.load(Ordering::SeqCst));
    println!("{}",result.text);
    Ok(())
}
