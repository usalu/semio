//! 📑️ Copies a bounded cohort of stable regular snapshot leaves through physical roots.
use semio_framework_filesystem_workspace::{validate_relative, EntryFacts, ErrorKind, Workspace};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/batch-files.json")).expect("snapshot file batch"));

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request { version:u8, source:PathBuf, target:PathBuf, paths:Vec<String>, retries:usize }

fn disjoint(root: &Path, other: &Workspace) -> bool {
    let Ok(identity) = other.root_identity() else { return false; };
    let Ok(path) = root.canonicalize() else { return false; };
    path.ancestors().all(|parent| Workspace::new(parent).and_then(|w| w.root_identity()).is_ok_and(|id| id!=identity))
}

fn fingerprint(facts: EntryFacts) -> Option<String> {
    let modified = match facts.modified?.duration_since(UNIX_EPOCH) {
        Ok(span) => i128::try_from(span.as_nanos()).ok()?,
        Err(error) => -i128::try_from(error.duration().as_nanos()).ok()?,
    };
    let flag = if cfg!(unix) && facts.native_mode() & 0o111 != 0 { "x" } else { "-" };
    Some(format!("{}:{}:{}:{}:",facts.byte_length(),modified,facts.physical_identity().1,flag))
}

/// 👁️ What one read attempt of one live file showed (twin of `🎚️convergence/🟦️.ts`).
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(crate) enum Observation { Stable, Moved, Torn, Absent }

/// 🎚️ The bounded convergence rule of one file: the first stable read is stable, a missing file is absent, and after `attempts` reads a file that moved is churned and one never read completely is lost; fewer reads leave the verdict open (`retry`). Never waits for quiet.
pub(crate) fn converge(observations:&[Observation],attempts:usize) -> (&'static str,usize) {
    let mut moved=false;
    for (index,observation) in observations.iter().enumerate() {
        if index>=attempts { break; }
        match observation {
            Observation::Stable => return ("stable",index+1),
            Observation::Absent => return ("absent",index+1),
            Observation::Moved => moved=true,
            Observation::Torn => {}
        }
    }
    let used=observations.len().min(attempts);
    if used<attempts { return ("retry",used); }
    (if moved {"churned"} else {"lost"},used)
}

fn copy(source:&Workspace,target:&Workspace,path:&str,retries:usize,stop:&dyn Fn()->bool) -> Value {
    let mut seen=Vec::new();
    while converge(&seen,retries).0=="retry" {
        if stop() { break; }
        match source.copy_regular_to(target,path,stop) {
            Ok(Some((facts,digest))) => return fingerprint(facts).map(|stamp|json!([stamp,digest])).unwrap_or(Value::Bool(false)),
            Ok(None) => return Value::Null,
            Err(error) if matches!(error.kind,ErrorKind::Conflict) => seen.push(Observation::Moved),
            Err(error) if matches!(error.kind,ErrorKind::Busy) => seen.push(Observation::Torn),
            Err(_) => break,
        }
    }
    Value::Bool(false)
}

fn scope(source:&Path,target:&Path,paths:&[String])->Result<(Workspace,Workspace),i32> {
    let mut names=BTreeSet::new();
    for path in paths {
        validate_relative(path).map_err(|_|2)?;
        if !names.insert(path.to_lowercase()) {return Err(2);}
    }
    if names.iter().any(|name|name.match_indices('/').any(|(i,_)|names.contains(&name[..i]))) {return Err(2);}
    let live=Workspace::new(source).map_err(|_|2)?;
    let held=Workspace::new(target).map_err(|_|2)?;
    if !disjoint(source,&held)||!disjoint(target,&live) {return Err(2);}
    Ok((live,held))
}

fn execute(stop:&(dyn Fn()->bool+Sync)) -> Result<(),i32> {
    let protocol=&CONTRACT["definitions"]["Protocol"]["const"];
    let max=protocol["maximumRequestBytes"].as_u64().unwrap();
    let body=super::snapshot_request_bytes(max,protocol["maximumMilliseconds"].as_u64().ok_or(2)?,stop)?;
    let request:Request=serde_json::from_slice(&body).map_err(|_|2)?;
    let policy=&CONTRACT["definitions"]["Request"]["properties"];
    if u64::from(request.version)!=policy["version"]["const"].as_u64().ok_or(2)? || request.paths.is_empty() || request.paths.len()>protocol["maximumFiles"].as_u64().unwrap() as usize
        || request.retries==0 || request.retries>policy["retries"]["maximum"].as_u64().unwrap() as usize
        || !request.source.is_absolute() || !request.target.is_absolute() {return Err(2);}
    let (source,target)=scope(&request.source,&request.target,&request.paths)?;
    let mut results=vec![Value::Null;request.paths.len()];
    visit(&request.paths,&mut results,protocol,stop,&|path|copy(&source,&target,path,request.retries,stop))?;
    if stop(){return Err(130);}
    use semio_framework_process_stdio::WorkerOutput;
    use std::io::{BufWriter,Write};
    let stdout=WorkerOutput::stdout(stop).map_err(|_|if stop(){130}else{1})?;
    let mut output=BufWriter::with_capacity(65536,stdout);
    serde_json::to_writer(&mut output,&json!({"version":request.version,"results":results})).map_err(|_|if stop(){130}else{1})?;
    output.flush().map_err(|_|if stop(){130}else{1})
}

pub fn run(stop:&(dyn Fn()->bool+Sync))->i32 {execute(stop).err().unwrap_or(0)}


fn visit<T:Send>(paths:&[String],results:&mut [T],protocol:&Value,stop:&(dyn Fn()->bool+Sync),evaluate:&(dyn Fn(&str)->T+Sync)) -> Result<(),i32> {
    let count=paths.len();
    let workers=count.min(protocol["maximumWorkers"].as_u64().unwrap() as usize);
    std::thread::scope(|scope| {
        let mut running=Vec::new();
        let stride=count.div_ceil(workers);
        for (paths,output) in paths.chunks(stride).zip(results.chunks_mut(stride)) {
            running.push(std::thread::Builder::new().spawn_scoped(scope,move || {
                for (path,slot) in paths.iter().zip(output) {
                    if stop(){break;}
                    *slot=evaluate(path);
                }
            }).map_err(|_|1)?);
        }
        for thread in running {thread.join().map_err(|_|1)?;}
        Ok(())
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CompareRequest { version:u8, source:PathBuf, target:PathBuf, paths:Vec<String> }

static COMPARE:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("🧬️schema/overlay-bytes.json")).expect("overlay comparison contract"));

/// 📏️ Compares a cohort without modifying either admitted root.
pub fn compare(stop:&(dyn Fn()->bool+Sync)) -> i32 {
    fn execute(stop:&(dyn Fn()->bool+Sync)) -> Result<(),i32> {
        use semio_framework_process_stdio::{read_stdin_prefix,WorkerOutput};
        use std::time::{Duration,Instant};
        let protocol=&COMPARE["definitions"]["Protocol"]["const"];
        let duration=Duration::from_millis(protocol["maximumMilliseconds"].as_u64().unwrap());
        let started=Instant::now();
        let cancelled=||stop()||started.elapsed()>=duration;
        let ceiling=protocol["maximumRequestBytes"].as_u64().unwrap();
        let raw=read_stdin_prefix(ceiling+1,duration,&cancelled).map_err(|_|if stop(){130}else{75})?;
        if raw.len() as u64>ceiling {return Err(75);}
        let request:CompareRequest=serde_json::from_slice(&raw).map_err(|_|2)?;
        if request.version!=1||request.paths.is_empty()||request.paths.len()>protocol["maximumFiles"].as_u64().unwrap() as usize
            || !request.source.is_absolute()||!request.target.is_absolute() {return Err(2);}
        let (source,target)=scope(&request.source,&request.target,&request.paths)?;
        let mut matches=vec![None;request.paths.len()];
        visit(&request.paths,&mut matches,protocol,&cancelled,&|path|source.regular_bytes_equal(&target,path,&cancelled).ok())?;
        if cancelled(){return Err(if stop(){130}else{75});}
        use std::io::{BufWriter,Write};
        let stdout=WorkerOutput::stdout(&cancelled).map_err(|_|if stop(){130}else{75})?;
        let mut output=BufWriter::with_capacity(65536,stdout);
        serde_json::to_writer(&mut output,&json!({"version":1,"matches":matches})).map_err(|_|if stop(){130}else{75})?;
        output.flush().map_err(|_|if stop(){130}else{75})
    }
    execute(stop).err().unwrap_or(0)
}

#[cfg(test)]
mod convergence_tests {
    use super::{converge,Observation};

    #[test]
    fn every_declared_case_is_decided_as_the_shared_fixture_says() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../🎚️convergence/🧪️tests/🔣️.json")).expect("convergence fixture");
        let cases=fixture["cases"].as_array().expect("cases");
        assert!(!cases.is_empty());
        for case in cases {
            let observations:Vec<Observation>=case["observations"].as_array().unwrap().iter().map(|value|match value.as_str().unwrap() {
                "stable"=>Observation::Stable,"moved"=>Observation::Moved,"torn"=>Observation::Torn,"absent"=>Observation::Absent,other=>panic!("undeclared observation {other}"),
            }).collect();
            let verdict=converge(&observations,case["attempts"].as_u64().unwrap() as usize);
            assert_eq!(verdict,(case["outcome"].as_str().unwrap(),case["used"].as_u64().unwrap() as usize),"{}",case["id"]);
        }
    }

    #[test]
    fn a_file_that_changes_on_every_attempt_always_ends_after_the_bound() {
        for attempts in 1..=16usize {
            assert_eq!(converge(&vec![Observation::Moved;attempts*3],attempts),("churned",attempts));
        }
    }
}
