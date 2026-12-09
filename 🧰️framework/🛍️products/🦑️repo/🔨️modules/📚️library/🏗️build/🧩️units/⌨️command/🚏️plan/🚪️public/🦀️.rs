//! 🚪️ Coordinates ordinary indexed unit plans within the native repository entry.

use super::{matches_source,plan,port,unavailable,Plan,Source,CANCELLED,POLICY};
use crate::repo_cli::{owned_child,run_record::Run,script_runtime,tools,version};
use serde_json::Value;
use std::sync::Mutex;
use std::collections::{HashMap,HashSet};
use std::fs;
use std::io::{self,Write};
use std::path::{Component,Path,PathBuf};
use std::time::{Duration,Instant};
use std::sync::LazyLock;

const DOMAIN:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units";
use semio_framework_repo_library_build_unit_planner::{source_inventory,BAZEL_RULE,UNIT_SCHEMA};
use semio_framework_repo_library_build_unit_exec::{self as exec,engine::{self,RunMode,RunOptions}};
const INVENTORY_SCHEMA: &str = include_str!("../../../📁️inventory/🔣️.json");
static INDEX: LazyLock<Value> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(INVENTORY_SCHEMA).expect("unit inventory schema");
    schema["definitions"]["Indexed"]["const"].clone()
});
static UNIT_KEYS:LazyLock<Vec<String>>=LazyLock::new(|| {
    let schema:Value=serde_json::from_str(UNIT_SCHEMA).unwrap();
    schema["definitions"]["Unit"]["required"].as_array().unwrap().iter().filter_map(Value::as_str).map(str::to_owned).collect()
});

#[derive(Clone,Copy)]
enum Emit { Nx, Bazel }

#[derive(Default)]
struct Options<'a> {
    source: &'a str,
    directory: Option<&'a str>,
    file: Option<&'a str>,
    output: Option<&'a str>,
    emit: Option<Emit>,
    json: bool,
    run: bool,
    receipts: Option<&'a str>,
    only: Vec<&'a str>,
    concurrency:usize,
}

fn options(args:&[String])->Option<Options<'_>> {
    let mut words=args.iter().map(String::as_str);
    let mut operation=words.next()?;
    if operation=="build" { operation=words.next()?; }
    if operation!="units" { return None; }
    let operation=words.next()?;
    let emit=match operation {
        "plan"|"run"=>None,
        "emit"=>Some(match words.next()?{"nx"=>Emit::Nx,"bazel"=>Emit::Bazel,_=>return None}),
        _=>return None,
    };
    let mut options=Options{run:operation=="run",emit,..Options::default()};
    let mut source=None;
    let mut language=None;
    let mut concurrency=None;
    while let Some(word)=words.next() {
        let (key,inline)=word.split_once('=').map_or((word,None),|(key,value)|(key,Some(value)));
        let value=|words:&mut _|inline.or_else(||Iterator::next(words)).filter(|value|!value.is_empty()&&!value.starts_with("--"));
        match key {
            "--for" if source.is_none()=>source=Some(value(&mut words)?),
            "--root" if options.directory.is_none()=>options.directory=Some(value(&mut words)?),
            "--file" if emit.is_none()&&options.file.is_none()=>options.file=Some(value(&mut words)?),
            "--out" if emit.is_some()&&options.output.is_none()=>options.output=Some(value(&mut words)?),
            "--language" if language.is_none()=>language=Some(value(&mut words)?),
            "--receipts" if options.run&&options.receipts.is_none()=>options.receipts=Some(value(&mut words)?),
            "--only" if options.run=>options.only.push(value(&mut words)?),
            "--concurrency" if options.run&&concurrency.is_none()=>concurrency=Some(value(&mut words)?.parse::<u8>().ok().filter(|value|(1..=16).contains(value))?),
            "--json" if inline.is_none()&&!options.json=>options.json=true,
            _=>return None,
        }
    }
    options.source=match source? {
        value @ ("wit"|"python")=>value,
        value @ "tex" if emit.is_none()=>value,
        value @ ("go"|"cpp") if options.run=>value,
        _=>return None,
    };
    options.concurrency=concurrency.unwrap_or(1) as usize;
    (emit.is_some()==options.output.is_some() && language.is_none_or(|value|matches!(value,"en"|"de"))).then_some(options)
}

fn number(key:&str)->u64 { port()[key].as_u64().unwrap() }

fn cpp_plan(root:&Path,directory:&Path,language:&str,profile:bool,cancelled:&(dyn Fn()->bool+Sync))->Result<Plan,i32>{
    let exe=std::env::current_exe().map_err(|_|2)?;
    let mut command=std::process::Command::new(&exe);
    command.arg("--repo").arg(root).args(["units","plan","--for=cpp","--json","--root"]).arg(directory)
        .env("SEMIO_TOOL_REPO",&exe).env("SEMIO_LANGUAGE",language).current_dir(root);
    let maximum=number("maximumBytes") as usize;
    let result=owned_child::capture_output_scoped(command,Duration::from_millis(number("maximumCppCoordinatorMilliseconds")),maximum,Some(cancelled),||{}).map_err(|_|2)?;
    if result.interruption.is_some()||result.child_signal.is_some(){return Err(CANCELLED);}
    if profile||result.exit!=Some(0)||result.overflow{eprint!("{}",String::from_utf8_lossy(&result.stderr));}
    if result.exit!=Some(0)||result.overflow{return Err(2);}
    Plan::from_document(std::str::from_utf8(&result.stdout).map_err(|_|2)?,maximum,cancelled)
        .map_err(|code|if code==CANCELLED{CANCELLED}else{2})
}

fn tool(root:&Path,directory:&Path,args:&[String],public:&[String],began:Instant,language:&str)->Result<String,i32> {
    let command=tools::prepare_light_probe(root,directory,"git",args,public).ok_or_else(unavailable)?;
    let mut progress=Instant::now();
    let result=owned_child::capture_output(command,Duration::from_millis(number("maximumIndexedInventoryMilliseconds")),
        number("maximumIndexedInventoryBytes") as usize,||{
            if progress.elapsed()>=Duration::from_millis(number("progressMilliseconds")) {
                let message=if language=="de" {"Einheiten: lese den Git-Index"} else {"Units: reading the Git index"};
                eprintln!("{message} ({:.0} s)",began.elapsed().as_secs_f64());
                progress=Instant::now();
            }
        }).map_err(|_|unavailable())?;
    if result.interruption.is_some() { return Err(CANCELLED); }
    if let Some(signal)=result.child_signal { return Err(128+signal); }
    if result.exit!=Some(0)||result.overflow { return Err(unavailable()); }
    Ok(String::from_utf8_lossy(&result.stdout).into_owned())
}

#[derive(Default)]
struct TaggedFiles {
    records: HashMap<String, (usize,bool)>,
    accepted_bytes: usize,
    partial: Vec<u8>,
    invalid: bool,
}

impl TaggedFiles {
    fn consume(&mut self,source:&str,chunk:&[u8]) {
        let maximum_path=super::CONTRACT["definitions"]["Files"]["items"]["maxLength"].as_u64().unwrap() as usize;
        for part in chunk.split_inclusive(|byte|*byte==0) {
            if self.invalid { break; }
            if self.partial.len()+part.len()>maximum_path*4+3 { self.invalid=true; break; }
            self.partial.extend_from_slice(part);
            if self.partial.last()!=Some(&0) { continue; }
            self.partial.pop();
            let mut row=std::mem::take(&mut self.partial);
            self.invalid=self.insert(source,&row,maximum_path).is_err();
            row.clear();
            self.partial=row;
        }
    }

    fn insert(&mut self,source:&str,row:&[u8],maximum_path:usize)->Result<(),i32> {
        let (tag,path)=std::str::from_utf8(row).map_err(|_|unavailable())?.split_once(' ').ok_or_else(unavailable)?;
        if path.is_empty() || path.encode_utf16().count()>maximum_path { return Err(unavailable()); }
        if !matches_source(path,source) { return Ok(()); }
        let tracked=INDEX["tracked"].as_array().unwrap().iter().any(|value|value==tag);
        if (!tracked&&tag!=INDEX["untracked"].as_str().unwrap())||
            path.contains('\\')||path.split('/').any(|part|matches!(part,""|"."|".."))
            || Path::new(path).components().any(|part|!matches!(part,Component::Normal(_))) {return Err(unavailable());}
        if let Some((_,prior))=self.records.get_mut(path) {
            *prior|=tracked;
            return Ok(());
        }
        self.accepted_bytes+=path.len()+1;
        let ordinal=self.records.len();
        let maximum_paths=super::CONTRACT["definitions"]["Files"]["maxItems"].as_u64().unwrap() as usize;
        if ordinal>=maximum_paths || self.accepted_bytes>number("maximumIndexedInventoryBytes") as usize { return Err(unavailable()); }
        self.records.insert(path.to_owned(),(ordinal,tracked));
        Ok(())
    }

    fn finish(self,mut exists:impl FnMut(&str)->Result<bool,i32>) -> Result<Vec<String>,i32> {
        if self.invalid || !self.partial.is_empty() { return Err(unavailable()); }
        let mut candidates=self.records.into_iter().collect::<Vec<_>>();
        candidates.sort_unstable_by_key(|(_, (ordinal,_))|*ordinal);
        let mut files=Vec::new();
        for (path,(_,tracked)) in candidates {
            if !tracked||exists(&path)?{files.push(path);}
        }
        Ok(files)
    }
}

fn inventory(root:&Path,directory:&Path,public:&[String],began:Instant,language:&str,source:&str,cancelled:&dyn Fn()->bool)->Result<Vec<String>,i32> {
    let marker=directory.join(".git");
    let metadata=marker.symlink_metadata().map_err(|_|unavailable())?;
    let index=if metadata.is_dir() {
        marker.join("index")
    } else if metadata.is_file() {
        let args=["rev-parse","--path-format=absolute","--git-path","index"].map(str::to_owned);
        let path=PathBuf::from(tool(root,directory,&args,public,began,language)?.trim());
        if !path.is_absolute() { return Err(unavailable()); }
        path
    } else { return Err(unavailable()); };
    if !index.symlink_metadata().is_ok_and(|metadata|metadata.is_file()) { return Err(unavailable()); }
    let selector=&POLICY["sources"][source];
    let mut args=INDEX["arguments"].as_array().unwrap().iter().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
    for (field,prefix) in [("names",":(glob)**/"),("suffixes",":(glob)**/*"),("foldedSuffixes",":(icase,glob)**/*")] {
        args.extend(selector[field].as_array().unwrap().iter().filter_map(Value::as_str).map(|name|format!("{prefix}{name}")));
    }
    if source=="python" {
        args.extend(POLICY["python"]["skipDirectories"].as_array().unwrap().iter().filter_map(Value::as_str).map(|name|format!(":(exclude,glob)**/{name}/**")));
    }
    let command=tools::prepare_light_probe(root,directory,"git",&args,public).ok_or_else(unavailable)?;
    let mut progress=Instant::now();
    let mut records=TaggedFiles::default();
    let result=owned_child::capture_streamed_stdout(command,Duration::from_millis(number("maximumIndexedInventoryMilliseconds")),4096,
        |bytes|records.consume(source,bytes),||{
            if progress.elapsed()>=Duration::from_millis(number("progressMilliseconds")) {
                let message=if language=="de" {"Einheiten: lese den Git-Index"} else {"Units: reading the Git index"};
                eprintln!("{message} ({:.0} s)",began.elapsed().as_secs_f64());
                progress=Instant::now();
            }
        }).map_err(|_|unavailable())?;
    if result.interruption.is_some() { return Err(CANCELLED); }
    if let Some(signal)=result.child_signal { return Err(128+signal); }
    if result.exit!=Some(0)||result.overflow { return Err(unavailable()); }
    records.finish(|path|{
        if cancelled(){return Err(CANCELLED);}
        match directory.join(path).symlink_metadata() {
            Ok(_)=>Ok(true),
            Err(error) if matches!(error.kind(),io::ErrorKind::NotFound|io::ErrorKind::NotADirectory)=>Ok(false),
            Err(_)=>Err(unavailable()),
        }
    })
}

fn python_toolchain(root:&Path,directory:&Path,args:&[String]) -> Result<String,i32> {
    let command=tools::prepare_light_probe(root,directory,"python3",&["--version".into()],args).ok_or_else(unavailable)?;
    let result=owned_child::capture_output(command,Duration::from_secs(5),4096,||{}).map_err(|_|unavailable())?;
    if result.interruption.is_some() { return Err(CANCELLED); }
    if let Some(signal)=result.child_signal { return Err(128+signal); }
    if result.exit!=Some(0)||result.overflow { return Err(unavailable()); }
    let stdout=String::from_utf8(result.stdout).map_err(|_|unavailable())?;
    let version=stdout.trim();
    if version.is_empty() || version.contains(['\n','\r']) { return Err(unavailable()); }
    Ok(version.to_owned())
}

fn ordered(value:&Value,keys:&[String],source:&str)->String {
    let fields=keys.iter().map(|key|{
        let rendered=if key=="action"&&source=="python" {
            let action=&value[key];
            let env=&action["env"];
            format!(r#"{{"argv":{},"env":{{"PYTHONPYCACHEPREFIX":{},"SOURCE_DATE_EPOCH":{},"SEMIO_PYTHON_MODULES":{}}}}}"#,
                action["argv"],env["PYTHONPYCACHEPREFIX"],env["SOURCE_DATE_EPOCH"],env["SEMIO_PYTHON_MODULES"])
        } else if key=="action"&&source=="tex" {
            let action=&value[key];
            let env=&action["env"];
            format!(r#"{{"argv":{},"env":{{"SOURCE_DATE_EPOCH":{},"FORCE_SOURCE_DATE":{},"SEMIO_TEX_STEM":{}}}}}"#,
                action["argv"],env["SOURCE_DATE_EPOCH"],env["FORCE_SOURCE_DATE"],env["SEMIO_TEX_STEM"])
        } else { value[key].to_string() };
        format!("{}:{rendered}",serde_json::to_string(key).unwrap())
    }).collect::<Vec<_>>();
    format!("{{{}}}",fields.join(","))
}

fn publish(root:&Path,options:Options<'_>,planned:Plan,language:&str,args:&[String],env:version::Environment<'_>,cancelled:&dyn Fn()->bool) -> Option<i32> {
    let keys=UNIT_KEYS.as_slice();
    let units=planned.graph["units"].as_array().unwrap().iter().map(|unit|ordered(unit,keys,options.source)).collect::<Vec<_>>();
    let compact=format!(r#"{{"version":1,"units":[{}]}}"#,units.join(","));
    let output=if options.json {
        let graph=serde_json::from_str::<&serde_json::value::RawValue>(&compact).ok()?;
        match semio_framework_repo_library_build_graph::projection::write_project(graph,4*number("maximumBytes") as usize,cancelled) {
            Ok(output)=>output,
            Err(_) if cancelled()=>return Some(CANCELLED),
            Err(_)=>return None,
        }
    } else {
        POLICY["messages"]["texts"]["planning"][language].as_str().unwrap()
            .replace("{units}",&planned.units.to_string()).replace("{edges}",&planned.edges.to_string())
            .replace("{layers}",&planned.layers.to_string())
    };
    if cancelled() { return Some(CANCELLED); }
    let publish=||options.file.map_or(Ok(()),|file|{
        let path=root.join(file);
        fs::create_dir_all(path.parent().unwrap_or(root))?;
        fs::write(&path,compact.as_bytes())
    });
    Some(record_publication(root,args,env,&output,cancelled,publish))
}

fn record_publication(root:&Path,args:&[String],env:version::Environment<'_>,output:&str,cancelled:&dyn Fn()->bool,
    write:impl FnOnce()->io::Result<()>) -> i32 {
    if cancelled() { return CANCELLED; }
    let mut record=Run::start(root,args,&env);
    let code=if let Err(error)=write().and_then(|_|{
        if cancelled() { return Err(io::Error::from(io::ErrorKind::Interrupted)); }
        writeln!(io::stdout().lock(),"{output}")
    }) {
        if error.kind()==io::ErrorKind::Interrupted && cancelled() {
            if let Some(record)=record { record.finish(CANCELLED); }
            return CANCELLED;
        }
        eprintln!("{error}");
        1
    } else { 0 };
    if let Some(record)=&mut record {
        if code==0 {
            record.copy(output.as_bytes());
            record.copy(b"\n");
        }
    }
    if let Some(record)=record { record.finish(code); }
    code
}

fn publish_emission(root:&Path,output:&str,mode:Emit,source:&str,plan:&Plan,language:&str,args:&[String],env:version::Environment<'_>,
    cancelled:&dyn Fn()->bool) -> Option<i32> {
    let output=Path::new(output);
    let out=if output.is_absolute() {output.to_path_buf()} else {
        let mut path=root.to_path_buf();
        for component in output.components() {
            match component {
                Component::Normal(part)=>path.push(part),
                Component::CurDir=>(),
                Component::ParentDir=>{path.pop();},
                _=>return None,
            }
        }
        path
    };
    let maximum=number("maximumBytes") as usize;
    let (spec_root,document,body,rule)=match mode {
        Emit::Nx=>match plan.nx(maximum,cancelled){
            Ok(result)=>(result.spec_root,result.document,result.bytes,None),
            Err(CANCELLED)=>return Some(CANCELLED),
            Err(_)=>return None,
        },
        Emit::Bazel=>{
            let route=root.join(DOMAIN).join("🏗️emit/⚖️rule/🔣️.json");
            if script_runtime::namespace::bounded_file(&route,BAZEL_RULE.len() as u64)?!=BAZEL_RULE.as_bytes(){return None;}
            let rule:Value=serde_json::from_str(BAZEL_RULE).ok()?;
            let rule=rule["source"].as_str()?.to_owned();
            let text=match plan.bazel(&[],language,maximum,number("maximumBazelVisits") as usize,cancelled){
                Ok(Some(text))=>text,
                Err(CANCELLED)=>return Some(CANCELLED),
                _=>return None,
            };
            ("specs","BUILD.bazel",text.into_bytes(),Some(rule))
        }
    };
    let mut remaining=(4*maximum).checked_sub(body.len()+rule.as_ref().map_or(0,String::len))?;
    let mut artifacts=Vec::new();
    let mut names=HashSet::new();
    for unit in plan.ordered_units() {
        if cancelled() { return Some(CANCELLED); }
        let name=Plan::emission_spec(unit["id"].as_str()?)?;
        let compact=ordered(unit,&UNIT_KEYS,source);
        let raw=serde_json::from_str::<&serde_json::value::RawValue>(&compact).ok()?;
        let pretty=match semio_framework_repo_library_build_graph::projection::write_project(raw,remaining,cancelled) {
            Ok(text)=>text,
            Err(_) if cancelled()=>return Some(CANCELLED),
            _=>return None,
        };
        remaining=remaining.checked_sub(pretty.len()+1)?;
        if !names.insert(name.clone()) { return None; }
        artifacts.push((name,pretty));
    }
    let zero="0";
    let message=POLICY["messages"]["texts"]["done"][language].as_str()?
        .replace("{ran}",&plan.units.to_string()).replace("{hit}",zero).replace("{cutoff}",zero).replace("{failed}",zero);
    #[cfg(windows)]
    let display=if output.is_absolute() {out.clone()} else {script_runtime::namespace::windows_spelling(&out)?};
    #[cfg(not(windows))]
    let display=&out;
    let message=format!("{message}: {}",display.display());
    if env("SEMIO_REPO_PROFILE").as_deref()==Some("1") {
        let target=match mode {Emit::Nx=>"nx",Emit::Bazel=>"bazel"};
        eprintln!("units.native-{target}-emit.served");
    }
    let write=||{
        let specs=out.join(spec_root);
        fs::create_dir_all(if artifacts.is_empty() {&out} else {&specs})?;
        for (spec,text) in artifacts {
            if cancelled() { return Err(io::Error::from(io::ErrorKind::Interrupted)); }
            fs::write(specs.join(spec),text+"\n")?;
        }
        if cancelled() { return Err(io::Error::from(io::ErrorKind::Interrupted)); }
        if let Some(rule)=rule {fs::write(out.join("units.bzl"),rule)?;}
        if cancelled(){return Err(io::Error::from(io::ErrorKind::Interrupted));}
        fs::write(out.join(document),body)
    };
    Some(record_publication(root,args,env,&message,cancelled,write))
}

pub(super) fn owned_route(env:version::Environment<'_>) -> bool {
    ["SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_USED","SEMIO_KILL_LEDGER","SEMIO_BUILD_TOOL","SEMIO_BUILD_WORKERS"]
        .iter().any(|name|env(name).is_some_and(|value|!value.is_empty()))
        || env("SEMIO_SOURCE_SNAPSHOT_FRESH").as_deref()==Some("1")
        || env("SEMIO_SOURCE_SNAPSHOT_MODE").is_some_and(|mode|mode!="off")
}

/// 🧩️ Runs the bounded indexed unit coordinator through the normal build-operation registry.
pub fn try_public(args:&[String])->Option<i32> {
    let options=options(args)?;
    let env=|name:&str|std::env::var(name).ok();
    let profile=env("SEMIO_REPO_PROFILE").as_deref()==Some("1");
    let deferred=|stage:&str|{
        if profile { eprintln!("units.native-coordinator.deferred\tstage={stage}"); }
        None
    };
    if owned_route(&env) { return None; }
    let began=Instant::now();
    let start=version::start_directory(&env).ok()?;
    let root=version::paired_root(&start).ok()??.canonicalize().ok()?;
    let policy=crate::repo_cli::lease_status::snapshot::document(&root.join(DOMAIN).join("🔣️.json"))?;
    if policy!=*POLICY ||
        script_runtime::namespace::bounded_file(&root.join(DOMAIN).join("📁️inventory/🔣️.json"),INVENTORY_SCHEMA.len() as u64)?!=INVENTORY_SCHEMA.as_bytes() ||
        script_runtime::namespace::bounded_file(&root.join(DOMAIN).join("🧬️schema/🔣️.json"),UNIT_SCHEMA.len() as u64)?!=UNIT_SCHEMA.as_bytes() { return None; }
    let directory=options.directory.map_or_else(||root.clone(),|path|root.join(path)).canonicalize().ok()?;
    if options.source=="tex"&&(!directory.starts_with(&root)
        ||script_runtime::namespace::bounded_file(&root.join(DOMAIN).join("📓️tex/🏃️execution/🔣️.json"),exec::tex::SCHEMA.len() as u64)?!=exec::tex::SCHEMA.as_bytes()){
        return deferred("tex-policy");
    }
    let registry=version::registry(&root).ok()?;
    let protocol=version::language_protocol(&root,&registry).ok()?;
    let language=version::language(&protocol,registry["languages"].as_array()?,args,&env,version::system_languages).ok()?;
    let stop=script_runtime::observe_cancellation()?;
    let last=Mutex::new(Instant::now());
    let cancelled=||{
        let mut last=last.lock().unwrap();
        if last.elapsed()>=Duration::from_millis(number("progressMilliseconds")) {
            let message=match (language,options.source) {
                ("de","wit")=>"Einheiten: plane die WIT-Pakete", ("de","go")=>"Einheiten: plane die Go-Pakete", ("de","cpp")=>"Einheiten: plane C/C++-Ziele", ("de","tex")=>"Einheiten: plane die TeX-Dokumente", ("de",_)=>"Einheiten: plane die Python-Module",
                (_,"wit")=>"Units: planning WIT packages", (_,"go")=>"Units: planning Go packages", (_,"cpp")=>"Units: planning C/C++ targets", (_,"tex")=>"Units: planning TeX documents", _=>"Units: planning Python modules",
            };
            eprintln!("{message} ({:.0} s)",began.elapsed().as_secs_f64());
            *last=Instant::now();
        }
        stop()
    };
    let proven_physical=(options.source=="tex"||options.run&&matches!(options.source,"python"|"go"))&&directory.starts_with(&root)
        &&directory.join(".git").symlink_metadata().is_err_and(|error|error.kind()==io::ErrorKind::NotFound);
    let read_files=if options.source=="cpp"{Ok(Vec::new())}else if proven_physical{
        source_inventory::inventory_names(&directory,options.source,&cancelled).map_err(|error|
            if error.kind()==io::ErrorKind::Interrupted{CANCELLED}else{unavailable()})
            .and_then(|files|if files.iter().all(|name|semio_framework_repo_library_build_unit_planner::unit_target_name(name).is_some()){
                Ok(files)
            }else{Err(unavailable())})
    }else{inventory(&root,&directory,args,began,language,options.source,&cancelled)};
    let files=match read_files {
        Ok(files)=>files,
        Err(status) if status>=128=>return Some(status),
        Err(_)=>return deferred("inventory"),
    };
    if options.run {
        if script_runtime::namespace::bounded_file(&root.join(DOMAIN).join("🏃️exec/🔣️.json"),exec::SCHEMA.len() as u64)?!=exec::SCHEMA.as_bytes(){return None;}
        let tectonic=if options.source=="tex"{
            match tools::verified_native_provider(&root,"tectonic",&cancelled){
                Some(provider)=>Some(format!("Tectonic {}",provider.version)),
                None if stop()=>return Some(CANCELLED),
                None=>return deferred("tex-provider"),
            }
        }else{None};
        let tex=|cwd:&Path,tail:&[String],version:&str|
            super::exec::registered_tex(&root,cwd,tail,version,language,profile,&stop);
        let cpp_plan=if options.source=="cpp"{
            if !directory.starts_with(&root)||script_runtime::namespace::bounded_file(&root.join(DOMAIN).join("🛠️cpp/🏃️execution/🔣️.json"),exec::cpp::SCHEMA.len() as u64)?!=exec::cpp::SCHEMA.as_bytes(){return None;}
            match cpp_plan(&root,&directory,language,profile,&cancelled){Ok(plan)=>Some(plan),Err(code)=>return Some(code)}
        }else{None};
        let cpp=|cwd:&Path,driver:&str,tail:&[String],version:&str|
            super::exec::registered_cpp(&root,cwd,driver,tail,version,language,profile,&stop);
        let python=if options.source=="python"{
            match super::exec::PythonCompiler::prepare(&root,args,&directory,language,Some(&stop)){
                Ok(compiler)=>Some(compiler),
                Err(CANCELLED)=>return Some(CANCELLED),
                Err(_)=>return deferred("toolchain"),
            }
        }else{None};
        let compile=|cwd:&Path,sources:&[&str],toolchain:&str,cache:&Path|
            python.as_ref().ok_or(exec::DEFERRED)?.compile(cwd,sources,toolchain,cache);
        let provider=if options.source=="go"{
            match tools::verified_native_provider(&root,"go",&cancelled){
                Some(provider)=>Some(provider),None if stop()=>return Some(CANCELLED),None=>return deferred("go-provider"),
            }
        }else{None};
        let go=|cwd:&Path,tail:&[String],environment:&std::collections::BTreeMap<&str,&str>,version:&str|
            super::exec::registered_go(&root,cwd,tail,environment,version,language,profile,&stop,provider.as_ref().map(|value|value.program.as_path()));
        let mut files=files;
        let go_plan=if let Some(provider)=&provider{
            let os=if cfg!(target_os="macos"){"darwin"}else{std::env::consts::OS};
            let arch=if cfg!(target_arch="x86_64"){"amd64"}else{"arm64"};
            let version=format!("go version go{} {os}/{arch}",provider.version);
            match exec::go::context::prepare(&root,&directory,std::mem::take(&mut files),options.receipts,
                &version,&provider.binding,&provider.program,&go,&cancelled){
                Ok(mut plan)=>{files=std::mem::take(&mut plan.files);Some(plan)},
                Err(exec::DEFERRED)=>return deferred("go-context"),
                Err(code)=>return Some(code),
            }
        }else{None};
        let mode=if let Some(plan)=&cpp_plan{
            files=plan.ordered_units().flat_map(|unit|["sources","inputs"].into_iter().flat_map(|key|unit[key].as_array().unwrap().iter().filter_map(Value::as_str).map(str::to_owned))).collect();
            RunMode::Cpp{plan,runner:&cpp}
        }else if let Some(plan)=&go_plan{RunMode::Go{context:&plan.request,runner:&go}}
            else if let Some(toolchain)=&tectonic{RunMode::Tex{toolchain,runner:&tex}}
            else{python.as_ref().map_or(RunMode::Wit,|compiler|RunMode::Python{toolchain:&compiler.version,runner:&compile})};
        let run=RunOptions{only:options.only,receipts:options.receipts,file:options.file,json:options.json,concurrency:options.concurrency};
        let(mut record,mut ready)=(None,false);
        let write=|line:&str,record:&mut Option<Run>|{
            if let Some(record)=record{record.copy(line.as_bytes());record.copy(b"\n");}
            writeln!(io::stdout().lock(),"{line}")
        };
        let mut pipe_error=false;
        if profile{eprintln!("units.native-{}-run.started",options.source);}
        let result=engine::run(&root,&directory,files,run,mode,language,&cancelled,&mut |event|{
            if let Some(line)=event{pipe_error|=write(line,&mut record).is_err();}
            else{ready=true;record=Run::start(&root,args,&env);}
        });
        let code=match result{
            Ok(result)=>{
                if profile{eprintln!("units.native-{}-run.served\telapsed-ms={:.1}",options.source,began.elapsed().as_secs_f64()*1000.);}
                let cached=go_plan.as_ref().map(|plan|plan.persist(&root,&cancelled)).transpose();
                let broken=write(&result.text,&mut record).is_err()||pipe_error||cached.is_err();
                if result.failed!=0||result.blocked!=0{
                    eprintln!("{} units failed, {} blocked\n{} Einheiten fehlgeschlagen, {} blockiert",
                        result.failed,result.blocked,result.failed,result.blocked);
                    1
                }else{u8::from(broken) as i32}
            }
            Err(CANCELLED)=>CANCELLED,
            Err(code) if !ready&&code==exec::DEFERRED=>return deferred("unit-run"),
            Err(_)=>{eprintln!("{}",if language=="de"{"Einheitenlauf konnte nicht abgeschlossen werden"}else{"Could not finish the unit run"});2},
        };
        if let Some(record)=record{record.finish(code);}
        return Some(code);
    }
    let read_elapsed=began.elapsed();
    let toolchain;
    let source=if options.source=="python" {
        toolchain=match python_toolchain(&root,&directory,args) {
            Ok(value)=>value,
            Err(status) if status>=128=>return Some(status),
            Err(_)=>return deferred("toolchain"),
        };
        Source::Python(&toolchain)
    } else if options.source=="tex" {
        toolchain=format!("Tectonic {}",tools::declared_tool_version(&root,"tectonic")?);
        Source::Tex(&toolchain)
    } else { Source::Wit };
    let value=match plan(&directory,files,source,&cancelled) {
        Ok(value)=>value,
        Err(CANCELLED)=>return Some(CANCELLED),
        Err(_)=>return deferred("planner"),
    };
    if stop(){return Some(CANCELLED);}
    if profile {
        eprintln!("units.native-coordinator.served\tinventory-ms={:.1}\tplan-ms={:.1}",read_elapsed.as_secs_f64()*1000.,
            (began.elapsed()-read_elapsed).as_secs_f64()*1000.);
    }
    if let (Some(mode),Some(output))=(options.emit,options.output) {
        return publish_emission(&root,output,mode,options.source,&value,language,args,&env,&cancelled).or_else(||deferred("emit"));
    }
    publish(&root,options,value,language,args,&env,&stop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tagged_records_settle_across_arbitrary_pipe_boundaries() {
        let fixture:Value=serde_json::from_str(include_str!("../🧪️tests/🔖️indexed.json")).unwrap();
        let wire=fixture["wire"].as_array().unwrap().iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\0")+"\0";
        let mut complete=TaggedFiles::default();
        for chunk in wire.as_bytes().chunks(1) { complete.consume("wit",chunk); }
        assert_eq!(serde_json::json!(complete.finish(|path|Ok(path!=fixture["removed"].as_str().unwrap())).unwrap()),fixture["streamed"]);
        let mut truncated=TaggedFiles::default();
        truncated.consume("wit",&wire.as_bytes()[..wire.len()-1]);
        assert_eq!(truncated.finish(|_|Ok(true)),Err(unavailable()));
    }
}
