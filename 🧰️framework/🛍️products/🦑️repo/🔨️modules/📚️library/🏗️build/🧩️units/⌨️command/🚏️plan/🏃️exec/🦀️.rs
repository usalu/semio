//! 🪄️ Dispatches scoped public unit actions from the native repository entry.

use crate::repo_cli::{owned_child,run_record::Run,script_runtime,tools,version};
use semio_framework_repo_library_build_unit_exec::{self as exec,CANCELLED,DEFERRED};
use semio_framework_repo_library_build_unit_planner::{POLICY,UNIT_SCHEMA};
use std::cell::{Cell,RefCell};
use std::io::{self,Write};
use std::path::Path;
use std::time::{Duration,Instant};

const DOMAIN:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units";

pub(super) struct PythonCompiler<'a>{
    root:&'a Path,public:&'a [String],program:std::ffi::OsString,
    pub version:String,language:&'a str,cancelled:Option<&'a (dyn Fn()->bool+Sync)>,
}

impl<'a> PythonCompiler<'a>{
    pub(super) fn prepare(root:&'a Path,public:&'a [String],cwd:&Path,language:&'a str,
        cancelled:Option<&'a (dyn Fn()->bool+Sync)>)->Result<Self,i32>{
        if std::env::vars_os().any(|(name,_)|name.to_string_lossy().to_ascii_uppercase().starts_with("PYTHON")){
            return Err(DEFERRED);
        }
        let rules=exec::python::compiler_policy();
        let command=tools::prepare_inherited_tool(root,cwd,rules.tool_alias,&["--version".into()],public)?;
        let program=command.get_program().to_owned();
        let observed=owned_child::capture_combined_scoped(command,Duration::from_secs(5),4096,cancelled,||{})
            .map_err(|error|if error.kind()==io::ErrorKind::Interrupted{CANCELLED}else{DEFERRED})?;
        if observed.signal.is_some(){return Err(CANCELLED);}
        let version=std::str::from_utf8(&observed.output).map_err(|_|DEFERRED)?.trim();
        if observed.exit!=Some(0)||!version.strip_prefix("Python 3.").and_then(|part|part.split('.').next())
            .and_then(|minor|minor.parse::<u32>().ok()).is_some_and(|minor|minor>=11){return Err(DEFERRED);}
        Ok(Self{root,public,program,version:version.into(),language,cancelled})
    }

    pub(super) fn compile(&self,cwd:&Path,sources:&[&str],expected:&str,cache:&Path)->Result<(bool,String),i32>{
        if self.version!=expected{return Err(DEFERRED);}
        let rules=exec::python::compiler_policy();
        let tail=exec::python::compiler_arguments(sources);
        let mut command=tools::prepare_light_probe(self.root,cwd,rules.tool_alias,&tail,self.public).ok_or(DEFERRED)?;
        if command.get_program()!=self.program{return Err(DEFERRED);}
        command.env(rules.cache_variable,cache).env(rules.epoch_variable,rules.epoch_value);
        let mut last=Instant::now();
        let mut first=std::env::var("SEMIO_REPO_PROFILE").as_deref()==Ok("1");
        let language=self.language;
        let result=owned_child::capture_combined_scoped(command,rules.timeout,rules.maximum_output,self.cancelled,||{
            if first{eprintln!("units.native-python-exec.compiler-running");first=false;}
            if last.elapsed()>=Duration::from_millis(exec::progress_milliseconds()){
                eprintln!("{}",if language=="de"{"Einheiten: Python kompiliert"}else{"Units: Python is compiling"});
                last=Instant::now();
            }
        }).map_err(|error|if error.kind()==io::ErrorKind::Interrupted{CANCELLED}else{2})?;
        if result.signal.is_some(){return Err(CANCELLED);}
        if result.timed_out||result.overflow{return Err(2);}
        Ok((result.exit==Some(0),String::from_utf8_lossy(&result.output).into_owned()))
    }
}

pub(super) fn registered_go(root:&Path,cwd:&Path,tail:&[String],environment:&std::collections::BTreeMap<&str,&str>,
    version:&str,language:&str,profile:bool,stop:&(dyn Fn()->bool+Sync),program:Option<&Path>)->Result<(bool,String),i32>{
        let mut command=std::process::Command::new(std::env::current_exe().map_err(|_|2)?);
        command.arg("--repo").arg(root).args(["tools","exec","--capture-tool-v1"])
            .arg(format!("--expect-tool-probe={version}")).arg("--cwd").arg(cwd).args(["go","--"]).args(tail).current_dir(root)
            .envs(environment).env("SEMIO_LANGUAGE",language);
        if let Some(program)=program{command.env("SEMIO_TOOL_GO",program);}
        for (name,_) in std::env::vars_os(){
            let name_text=name.to_string_lossy().to_ascii_uppercase();
            if (name_text.starts_with("GO")||name_text.starts_with("CGO_"))&&!environment.contains_key(name_text.as_str()){
                command.env_remove(name);
            }
        }
        let (maximum,timeout)=exec::tool_capture::limits();
        let mut last=Instant::now();
        if profile{eprintln!("units.native-go-exec.registered-tool\tverb={}",tail[0]);}
        let result=owned_child::capture_output_scoped(command,timeout+Duration::from_secs(60),maximum,Some(stop),||{
            if last.elapsed()>=Duration::from_millis(exec::progress_milliseconds()){
                eprintln!("{}",if language=="de"{"Einheiten: Go wartet auf Freigabe oder kompiliert"}else{"Units: Go is awaiting admission or compiling"});
                last=Instant::now();
            }
        })
            .map_err(|error|if error.kind()==io::ErrorKind::Interrupted{CANCELLED}else{2})?;
        if result.interruption.is_some()||result.child_signal.is_some(){return Err(CANCELLED);}
        if result.exit!=Some(0)||result.overflow{
            eprint!("{}",String::from_utf8_lossy(&result.stderr));
            return Err(2);
        }
        if profile{eprint!("{}",String::from_utf8_lossy(&result.stderr));}
        exec::tool_capture::decode(&result.stdout)
}

pub(super) fn registered_cpp(root:&Path,cwd:&Path,driver:&str,tail:&[String],version:&str,language:&str,
    profile:bool,stop:&(dyn Fn()->bool+Sync))->Result<(bool,String),i32>{
    registered_compiler(root,cwd,driver,tail,version,language,profile,stop,None,None)
}

fn registered_compiler(root:&Path,cwd:&Path,driver:&str,tail:&[String],version:&str,language:&str,profile:bool,
    stop:&(dyn Fn()->bool+Sync),program:Option<&Path>,env:Option<&std::collections::BTreeMap<&str,String>>)->Result<(bool,String),i32>{
    let mut command=std::process::Command::new(std::env::current_exe().map_err(|_|2)?);
    command.arg("--repo").arg(root).args(["tools","exec","--capture-tool-v1"]);
    if !version.is_empty(){command.arg(format!("--expect-tool-probe-line={version}"));}
    command.arg("--cwd").arg(cwd).args([driver,"--"]).args(tail).current_dir(root).env("SEMIO_LANGUAGE",language);
    let (maximum,timeout)=exec::tool_capture::limits();
    let mut last=Instant::now();
    let (engine,tool)=match driver{"tectonic"=>("tex","TeX"),"dotnet"=>("dotnet",".NET"),_=>("cpp","C/C++")};
    if let Some(program)=program{command.env("SEMIO_TOOL_TECTONIC",program);}
    if engine=="tex"{command.envs(exec::tex::environment());}
    if let Some(env)=env{command.envs(env);}
    if profile{eprintln!("units.native-{engine}-exec.registered-tool\tdriver={driver}");}
    let result=owned_child::capture_output_scoped(command,timeout+Duration::from_secs(60),maximum,Some(stop),||{
        if last.elapsed()>=Duration::from_millis(exec::progress_milliseconds()){
            if language=="de"{eprintln!("Einheiten: {tool} wartet auf Freigabe oder kompiliert");}
            else{eprintln!("Units: {tool} is awaiting admission or compiling");}
            last=Instant::now();
        }
    }).map_err(|error|if error.kind()==io::ErrorKind::Interrupted{CANCELLED}else{2})?;
    if result.interruption.is_some()||result.child_signal.is_some(){return Err(CANCELLED);}
    if result.exit!=Some(0)||result.overflow{
        eprint!("{}",String::from_utf8_lossy(&result.stderr));
        return Err(2);
    }
    if profile{eprint!("{}",String::from_utf8_lossy(&result.stderr));}
    exec::tool_capture::decode(&result.stdout)
}

pub(super) fn registered_tex(root:&Path,cwd:&Path,tail:&[String],version:&str,language:&str,profile:bool,
    stop:&(dyn Fn()->bool+Sync))->Result<(bool,String),i32>{
    let provider=tools::verified_native_provider(root,"tectonic",stop).ok_or_else(||if stop(){CANCELLED}else{2})?;
    if profile{eprintln!("units.native-tex-exec.pinned-tool\tversion={}",provider.version);}
    if version!=format!("Tectonic {}",provider.version){return Err(2);}
    let result=registered_compiler(root,cwd,"tectonic",tail,version,language,profile,stop,Some(&provider.program),None)?;
    let current=tools::verified_native_provider(root,"tectonic",stop).ok_or_else(||if stop(){CANCELLED}else{2})?;
    if current.binding!=provider.binding||current.program!=provider.program{return Err(2);}
    Ok(result)
}

pub(super) fn try_public(args:&[String])->Option<i32>{
    let prefix=usize::from(args.first().is_some_and(|word|word=="build"));
    if args.get(prefix).is_none_or(|word|word!="units"){return None;}
    let options=exec::arguments(&args[prefix+1..],None)?;
    let env=|name:&str|std::env::var(name).ok();
    if super::public::owned_route(&env)||env("SEMIO_UNITS_TRACE").is_some(){return None;}
    let start=version::start_directory(&env).ok()?;
    let root=version::paired_root(&start).ok()??.canonicalize().ok()?;
    let domain=root.join(DOMAIN);
    let bounded=|path:&str,length:usize|script_runtime::namespace::bounded_file(&domain.join(path),length as u64);
    if crate::repo_cli::lease_status::snapshot::document(&domain.join("🔣️.json"))?!=*POLICY
        || bounded("🧬️schema/🔣️.json",UNIT_SCHEMA.len())?!=UNIT_SCHEMA.as_bytes()
        || bounded("🏃️exec/🔣️.json",exec::SCHEMA.len())?!=exec::SCHEMA.as_bytes() {return None;}
    let registry=version::registry(&root).ok()?;
    let protocol=version::language_protocol(&root,&registry).ok()?;
    let language=version::language(&protocol,registry["languages"].as_array()?,args,&env,version::system_languages).ok()?;
    let message=if language=="de"{"Einheiten: prüfe die Quellen"}else{"Units: checking the sources"};
    let refusal=if language=="de"{"Die Einheit konnte im ausgewählten Repository nicht ausgeführt werden."}
        else{"The unit could not run within the selected repository."};
    let began=Instant::now();
    let last=Cell::new(began);
    let id=RefCell::new(String::new());
    let profile=env("SEMIO_REPO_PROFILE").as_deref()==Some("1");
    let signal=script_runtime::observe_cancellation()?;
    let cancelled=||{
        if last.get().elapsed()>=Duration::from_millis(exec::progress_milliseconds()){
            eprintln!("{message} ({:.0} s) {}",began.elapsed().as_secs_f64(),id.borrow());
            last.set(Instant::now());
        }
        signal()
    };
    let compile=|cwd:&Path,sources:&[&str],toolchain:&str,cache:&Path|
        PythonCompiler::prepare(&root,args,cwd,language,Some(&signal))?.compile(cwd,sources,toolchain,cache);
    let go=|cwd:&Path,tail:&[String],environment:&std::collections::BTreeMap<&str,&str>,version:&str|
        registered_go(&root,cwd,tail,environment,version,language,profile,&signal,None);
    let cpp=|cwd:&Path,program:&str,tail:&[String],version:&str|{
        if bounded("🛠️cpp/🏃️execution/🔣️.json",exec::cpp::SCHEMA.len()).as_deref()!=Some(exec::cpp::SCHEMA.as_bytes()){
            return Err(DEFERRED);
        }
        registered_cpp(&root,cwd,program,tail,version,language,profile,&signal)
    };
    let tex=|cwd:&Path,tail:&[String],version:&str|{
        if bounded("📓️tex/🏃️execution/🔣️.json",exec::tex::SCHEMA.len()).as_deref()!=Some(exec::tex::SCHEMA.as_bytes()){return Err(2);}
        registered_tex(&root,cwd,tail,version,language,profile,&signal)
    };
    let dotnet=|cwd:&Path,tail:&[String],env:&std::collections::BTreeMap<&str,String>,version:&str|{
        if bounded("🔷️dotnet/🏃️execution/🔣️.json",exec::dotnet::SCHEMA.len()).as_deref()!=Some(exec::dotnet::SCHEMA.as_bytes()){return Err(2);}
        registered_compiler(&root,cwd,"dotnet",tail,version,language,profile,&signal,None,Some(env))
    };
    let action=match exec::prepare(&root,options,language,&cancelled,&|unit|{
        *id.borrow_mut()=unit.to_owned();
        if profile{eprintln!("units.native-{}-exec.started\tunit={unit}",unit.split_once(':').unwrap().0);}
    },&exec::Runners{python:&compile,go:&go,cpp:&cpp,tex:&tex,dotnet:&dotnet}){
        Ok(action)=>action,
        Err(DEFERRED)=>return None,
        Err(CANCELLED)=>return Some(CANCELLED),
        Err(code)=>{eprintln!("{refusal}");return Some(code);},
    };
    let mut record=Run::start(&root,args,&env);
    let status=match action.publish(&cancelled){
        Ok(())=>{
            if profile{
                eprintln!("units.native-{}-exec.served\telapsed-ms={:.1}",
                    id.borrow().split_once(':').unwrap().0,began.elapsed().as_secs_f64()*1000.);
            }
            let mut output=action.message.clone();
            if !action.diagnostics.is_empty(){output.push('\n');output.push_str(&action.diagnostics);}
            output.push('\n');
            let written=io::stdout().lock().write_all(output.as_bytes());
            if written.is_ok(){if let Some(log)=&mut record{log.copy(output.as_bytes());}}
            if !action.success{eprintln!("{}",action.message);}
            if written.is_ok()&&action.success{0}else{1}
        }
        Err(code)=>{if code!=CANCELLED{eprintln!("{refusal}");}code},
    };
    if let Some(record)=record{record.finish(status);}
    Some(status)
}
