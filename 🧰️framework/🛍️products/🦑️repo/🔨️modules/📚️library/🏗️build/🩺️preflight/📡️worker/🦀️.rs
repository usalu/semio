//! 📡️ Exchanges closed preflight observations with the invocation that holds their execution scope.

use super::{cycles, diagnostics, outputs, physical, policy, preparation, read_facts, validator, SCHEMA};
use semio_framework_schema_validator::{JsonValue, ValidationControl};
use serde_json::{json, Value};
use std::{io::{self, BufRead, Read}, path::Path, process::Command, sync::LazyLock};

static WIRE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("closed preflight schema")["definitions"]["NativeWorker"]["const"].clone());

/// 🔗️ Binds the short-lived reader to the exact executable selected by the native launcher.
pub fn configure(command: &mut Command, executable: &Path) {
    command.env(WIRE["environment"].as_str().expect("preflight worker environment"), executable);
    command.env(WIRE["lawsEnvironment"].as_str().expect("preflight law worker environment"), executable);
}

/// 🚦️ Reports whether arguments address this worker without parsing public arguments.
pub fn matches(args: &[std::ffi::OsString]) -> bool {
    args.first().and_then(|first| first.to_str()) == WIRE["argument"].as_str()
}

/// 📨️ Runs a bounded preflight observation if the hidden worker is the selected program argument.
pub fn try_run(args: &[std::ffi::OsString], cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if !matches(args) { return None; }
    let response = (|| {
        let bound = WIRE["maximumGraphBytes"].as_u64().expect("preflight graph request bound");
        if args.len() == 2 && args[1].to_str() == WIRE["sourceArgument"].as_str() {
            let mut source = io::stdin().lock();
            let mut header = String::new();
            (&mut source).take(bound + 1).read_line(&mut header)?;
            if header.len() as u64 > bound || header.pop() != Some('\n') {
                return Err(io::Error::other("bounded preflight source stream header required"));
            }
            return answer_with_sources(&header, Some(&mut source), cancelled);
        }
        if args.len() != 1 { return Err(io::Error::other("one preflight protocol input required")); }
        let mut input = String::new();
        io::stdin().take(bound + 1).read_to_string(&mut input)?;
        if input.len() as u64 > bound { return Err(io::Error::other("bounded preflight input required")); }
        answer(&input,cancelled)
    })();
    Some(match response {
        Ok(value) => { println!("{value}"); 0 },
        Err(error) if error.kind() == io::ErrorKind::Interrupted => 130,
        Err(error) => { eprintln!("{error}"); 2 },
    })
}

fn answer(raw: &str, cancelled: &dyn Fn() -> bool) -> io::Result<Value> {
    answer_with_sources(raw, None, cancelled)
}

fn answer_with_sources(raw: &str, sources: Option<&mut dyn BufRead>, cancelled: &dyn Fn() -> bool) -> io::Result<Value> {
    let check = || if cancelled() { Err(io::Error::new(io::ErrorKind::Interrupted, "preflight cancelled")) } else { Ok(()) };
    check()?;
    let node_limit = WIRE["maximumGraphValidationNodes"].as_u64().expect("preflight graph node bound") as usize;
    let (request, _) = validator("NativeRequest").validate_document_with_control(raw,&ValidationControl::new(node_limit)).map_err(io::Error::other)?;
    let phase = request["phase"].as_str().expect("closed preflight phase");
    if sources.is_some() != (phase == "outputs") { return Err(io::Error::other("declared preflight source path stream required")); }
    let platform = physical::platform();
    let required = policy().platform(platform).ok_or_else(|| io::Error::other("unsupported preflight platform"))?;
    if !matches!(phase,"cycles"|"preparation"|"published"|"outputs") && raw.len() as u64 > WIRE["maximumBytes"].as_u64().expect("preflight request bound") {
        return Err(io::Error::other("bounded preflight input required"));
    }
    let result = if phase == "cycles" {
        let input=&request["input"];
        let number=|value:&JsonValue| value.as_f64().expect("admitted preflight graph index") as usize;
        let mut edges=Vec::new();
        for pair in input["edges"].as_array().expect("admitted preflight graph edge table") {
            check()?;
            let pair=pair.as_array().expect("admitted preflight graph edge");
            edges.push([number(&pair[0]),number(&pair[1])]);
        }
        json!(cycles::find(cycles::Input{nodes:number(&input["nodes"]),edges}, cancelled)?)
    } else if phase == "preparation" {
        let rows = serde_json::from_str(&request["input"].to_string()).map_err(io::Error::other)?;
        json!(preparation::evaluate(rows,&check)?)
    } else if phase == "published" {
        let row = serde_json::from_str(&request["input"].to_string()).map_err(io::Error::other)?;
        json!(preparation::publication(row,&check)?)
    } else if let Some(source) = sources {
        let rows = serde_json::from_str(&request["input"].to_string()).map_err(io::Error::other)?;
        let maximum = WIRE["maximumSourceBytes"].as_u64().expect("preflight source byte bound");
        let maximum_path = WIRE["maximumSourcePathBytes"].as_u64().expect("preflight source path bound");
        let maximum_reply = WIRE["maximumGraphBytes"].as_u64().expect("preflight graph reply bound") as usize;
        json!(outputs::evaluate(rows,source,maximum,maximum_path,maximum_reply,&check)?)
    } else if matches!(phase, "requirements" | "evaluate") {
        let facts = read_facts(&request["input"].to_string()).map_err(io::Error::other)?;
        if facts.platform != platform { return Err(io::Error::other("preflight facts must describe this platform")); }
        json!(diagnostics(required,&facts,phase == "evaluate"))
    } else {
        let directory = Path::new(request["input"].as_str().expect("closed physical preflight path"));
        if !directory.is_absolute() || directory.as_os_str().to_string_lossy().encode_utf16().count() > 256 {
            return Err(io::Error::other("bounded absolute preflight path required"));
        }
        if phase == "space" { json!(physical::available_bytes(directory)?) } else {
            let facts = physical::observe(directory, |_| check())?;
            json!({"facts":facts,"problems":diagnostics(required,&facts,false)})
        }
    };
    check()?;
    Ok(json!({"version":1,"phase":phase,"result":result}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_worker_uses_the_existing_volume_and_accepts_no_scopes() {
        let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("owned preflight worker artifacts");
        let path = Path::new(&parent).join(format!("pf-{}",std::process::id()));
        std::fs::create_dir(&path).unwrap();
        let cache = path.join("unallocated");
        let check_wire = |phase,input| {
            let raw = json!({"version":1,"phase":phase,"input":input}).to_string();
            let reply = answer(&raw,&||false).unwrap();
            validator("NativeReply").validate_json(&reply.to_string()).unwrap();
            reply["result"].clone()
        };
        let space = check_wire("space",json!(cache));
        assert!(space.as_u64().unwrap() > 0);
        #[cfg(not(windows))]
        {
            let data = check_wire("physical",json!(cache));
            assert_eq!(data["facts"]["platform"],physical::platform());
            #[cfg(target_os = "linux")]
            if std::env::var_os("SEMIO_TEST_LINUX_EXCHANGE").is_some() {
                assert_eq!(data["facts"]["exchange"],"supported");
                assert_eq!(data["facts"]["caseSensitive"],"yes");
            }
            let problems = check_wire("evaluate",data["facts"].clone());
            assert!(problems.as_array().unwrap().iter().any(|message| message["en"].as_str().unwrap().contains("missing executable:")));
        }
        assert!(!cache.exists());
        assert_eq!(std::fs::read_dir(&path).unwrap().count(),0);
        assert!(answer(r#"{"version":1,"phase":"space","input":"."}"#,&||false).is_err());
        assert!(answer(r#"{"version":1,"phase":"space","input":"/","bypass":true}"#,&||false).is_err());
        assert_eq!(answer("",&||true).unwrap_err().kind(),io::ErrorKind::Interrupted);
        let output = r#"{"version":1,"phase":"outputs","input":{"text":["p:build","build","project.json","src","**","source.ts"],"shapes":[[3,4,5]],"tasks":[{"id":0,"name":1,"manifest":2,"positive":[],"negative":[],"outputs":[{"shape":0,"hidden":false}]}]}}"#;
        assert!(answer(output,&||false).is_err());
        let observed = answer_with_sources(output,Some(&mut &b"src/new\nline/source.ts\0"[..]),&||false).unwrap();
        assert_eq!(observed["result"][0]["code"],"output-parent-of-source");
        assert_eq!(observed["result"][0]["declarations"][0]["key"],"targets.build.outputs");
        assert!(answer_with_sources(&output.replace("[3,4,5]","[3,4,6]"),Some(&mut &b""[..]),&||false).is_err());
        for malformed in [&b"src/missing-nul.ts"[..], &b"src/bad\xff.ts\0"[..], &b"\0"[..]] {
            assert!(answer_with_sources(output,Some(&mut &*malformed),&||false).is_err());
        }
        std::fs::remove_dir(path).unwrap();
    }
}
