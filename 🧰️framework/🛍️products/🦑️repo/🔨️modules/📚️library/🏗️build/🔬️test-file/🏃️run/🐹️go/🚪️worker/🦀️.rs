//! 🚪️ Executes the exact Go test selection through the existing registered tool gate.

use crate::repo_cli::{owned_child,script_runtime,tools,version};
use semio_framework_repo_test_runner::direct_test_file::go_execution;
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime,UNIX_EPOCH};

/// 🧷️ Binds the Original argument to this exact public launcher.
pub(crate) fn configure(command: &mut Command, executable: &Path) {
    let port=go_execution::port();
    command.env(port["environment"].as_str().unwrap(),executable);
    command.env(go_execution::plan_port()["environment"].as_str().unwrap(),executable);
}

/// 🐹️ Handles only the original Go test-file invocation and never bypasses tool admission.
pub fn try_run(args: &[OsString]) -> Option<i32> {
    let port=go_execution::port();
    let unavailable=port["unavailable"].as_i64()? as i32;
    if let [argument, root] = args {
        let planner = go_execution::plan_port();
        if argument == planner["argument"].as_str()? {
            return Some(plan(Path::new(root), planner).unwrap_or(unavailable));
        }
    }
    if args.len()!=1 || args[0]!=port["argument"].as_str()? { return None; }
    Some(run(port,unavailable).unwrap_or(unavailable))
}

fn plan(root: &Path, port: &serde_json::Value) -> Option<i32> {
    let launcher = std::env::var_os(port["environment"].as_str()?)?;
    if Path::new(&launcher).canonicalize().ok()? != std::env::current_exe().ok()?.canonicalize().ok()? || !root.is_absolute() { return None; }
    let root = root.canonicalize().ok()?;
    if version::paired_root(&root).ok()?? != root { return None; }
    let cancellation = script_runtime::observe_cancellation();
    let cancelled = || cancellation.as_ref().is_some_and(|check| check());
    let maximum = port["maximumRequestBytes"].as_u64()?;
    let mut request = String::new();
    io::stdin().lock().take(maximum + 1).read_to_string(&mut request).ok()?;
    let output = go_execution::outer_plan(&root, &request, &cancelled)?;
    writeln!(io::stdout().lock(), "{output}").ok()?;
    Some(0)
}

fn run(port:&serde_json::Value,unavailable:i32)->Option<i32>{
    let request=port["request"].as_str()?;
    let bytes=std::env::var(request).ok()?;
    let launcher=std::env::var_os(port["environment"].as_str()?)?;
    if Path::new(&launcher).canonicalize().ok()?!=std::env::current_exe().ok()?.canonicalize().ok()? {
        return None;
    }
    let envelope=std::env::var("SEMIO_SCRIPT_PROCESS_INVOCATION").ok()?;
    if envelope.len()>1024*1024 { return None; }
    let original:serde_json::Value=serde_json::from_str(&envelope).ok()?;
    let now=SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_millis();
    let deadline=original.get("deadlineEpochMilliseconds")?;
    let remaining=deadline.as_u64().map(u128::from);
    if original["version"]!=1 || original["policy"]["owner"]!="test-file"
        || !remaining.map_or(deadline.is_null()&&original["policy"]["maximumElapsedMilliseconds"]==0,|deadline|deadline>now) {
        return None;
    }
    let root=std::env::current_dir().ok()?.canonicalize().ok()?;
    if version::paired_root(&root).ok()?? != root { return None; }
    let caller=&original["capabilities"];
    if Path::new(caller["workspaceRoot"].as_str()?).canonicalize().ok()?!=root {
        return None;
    }
    let Some(selected)=go_execution::prepare(&root,&bytes,&||false) else {
        eprintln!("Original Go package selection required / Ursprüngliche Go-Paketauswahl erforderlich");
        return Some(2);
    };
    let directory=selected.directory.canonicalize().ok()?;
    let admitted=caller["launches"].as_array()?.iter().any(|launch|{
        let Some(words)=launch.as_array().and_then(|row|row.iter().map(serde_json::Value::as_str).collect::<Option<Vec<_>>>())else{return false;};
        let ["repo","tools","exec","--cwd",cwd,"go","--",command,package]=words.as_slice()else{return false;};
        selected.arguments==[*command,*package]&&Path::new(cwd).canonicalize().ok().as_ref()==Some(&directory)
    });
    if !admitted { return Some(2); }
    std::env::remove_var(request);
    let mut args=vec!["go".to_owned()];
    let profile=std::env::var("SEMIO_REPO_PROFILE").as_deref()==Ok("1");
    let direct=tools::prepare_admitted_go_test(&root,&selected.directory,&selected.arguments);
    if profile { eprintln!("test-file.native-go.served"); }
    let status=if let Some(command)=direct {
        if profile { eprintln!("test-file.native-go.direct"); }
        owned_child::run(command,None)
    }else{
        args.extend(selected.arguments);
        owned_child::registered_tool(&root,&selected.directory,&args,None).unwrap_or(1)
    };
    Some(if status==unavailable { 1 } else { status })
}
