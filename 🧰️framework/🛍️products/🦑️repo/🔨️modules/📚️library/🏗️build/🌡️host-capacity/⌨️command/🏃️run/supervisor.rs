//! 🎛️ Owns the native run record and the private child that holds the scheduler and capacity grants.
use super::{host_capacity,inherited,scheduled_run,session_store};
use crate::{owned_child,run_record::Run,scheduler,version,Invocation,Runtime};
use semio_framework_capacity_ledger::LedgerTransaction;
use semio_framework_capacity_run_request::{self as request,Policy};
use serde_json::{json,Value};
use std::{ffi::OsString,fs,hash::{BuildHasher,RandomState},io::{self,Write},path::{Path,PathBuf},process::Command};

struct Control(PathBuf);

impl Control {
    fn create(directory:&Path,token:&str)->io::Result<Self>{
        let path=directory.join(format!("{}{token}",scheduled_run::protocol("prefix")));
        let mut builder=fs::DirBuilder::new();
        #[cfg(unix)] {use std::os::unix::fs::DirBuilderExt;builder.mode(0o700);}
        builder.create(&path)?;
        Ok(Self(path))
    }

    fn publish(&self,record:&Value)->io::Result<()>{
        let path=self.0.join(scheduled_run::protocol("request"));
        let mut options=fs::OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)] {use std::os::unix::fs::OpenOptionsExt;options.mode(0o600);}
        let mut file=options.open(path)?;
        serde_json::to_writer(&mut file,record)?;
        file.flush()
    }
}

impl Drop for Control{
    fn drop(&mut self){
        for key in ["request","cancel","started"]{let _=fs::remove_file(self.0.join(scheduled_run::protocol(key)));}
        let _=fs::remove_dir(&self.0);
    }
}

pub(super) fn identifiers()->(String,String){
    let pid=std::process::id();
    let hi=RandomState::new().hash_one((pid,session_store::now(),0u8));
    let lo=RandomState::new().hash_one((pid,session_store::now(),1u8));
    let token=format!("{hi:016x}{lo:016x}");
    let uuid=format!("{}-{}-4{}-{:x}{}-{}",&token[..8],&token[8..12],&token[13..16],8+(lo>>60)%4,&token[17..20],&token[20..]);
    (token,uuid)
}

struct Arguments<'a>{
    flags:Vec<String>,
    operands:Vec<OsString>,
    language:&'a str,
}

fn arguments<'a>(input:&Invocation<'_>,root:&Path,registry:&'a Value,env:version::Environment<'_>)->Option<Arguments<'a>>{
    let (head,tail)=input.options.split_at(input.options.iter().position(|v|v=="--").unwrap_or(input.options.len()));
    let mut words=head.iter().map(String::as_str);
    let mut options=Vec::new();
    while let Some(word)=words.next(){
        match word{
            "--language"=>{if !matches!(words.next(),Some("en"|"de")){return None;}},
            "--language=en"|"--language=de"=>{},
            word=>options.push(word),
        }
    }
    let ["capacity","run",flags @ ..]=options.as_slice() else{return None};
    if tail.is_empty() && !flags.is_empty(){return None;}
    let protocol=version::language_protocol(root,registry).ok()?;
    let language=version::language(&protocol,registry["languages"].as_array()?,head,env,version::system_languages).ok()?;
    let operands=tail.iter().map(OsString::from).chain(input.tail.iter().cloned()).collect();
    Some(Arguments{flags:flags.iter().map(|flag|(*flag).to_owned()).collect(),operands,language})
}

pub(super) fn usage_fault(language:&str,error:&request::Error)->Option<i32>{
    if matches!(error,request::Error::Cancelled){return Some(130);}
    semio_framework_repo_profile::mark("capacity.native.usage",Some("run"));
    match error.usage_message(language){
        Some(message)=>{eprintln!("{message}");Some(1)},
        None=>{eprintln!("{error}");Some(2)},
    }
}

pub fn try_run(runtime:&dyn Runtime,input:&Invocation<'_>,root:&Path,cwd:&Path,executable:&Path,registry:&Value,env:version::Environment<'_>)->Option<i32>{
    let mut reason="arguments";
    let code=attempt(runtime,input,root,cwd,executable,registry,env,&mut reason);
    if code.is_none(){semio_framework_repo_profile::mark("capacity.native.declined",Some(reason));}
    code
}

fn attempt(runtime:&dyn Runtime,input:&Invocation<'_>,root:&Path,cwd:&Path,executable:&Path,registry:&Value,env:version::Environment<'_>,reason:&mut &'static str)->Option<i32>{
    let args=arguments(input,root,registry,env)?;
    let flags:Vec<OsString>=args.flags.iter().map(OsString::from).collect();
    let raw:Vec<_>=flags.iter().chain(&args.operands).cloned().collect();
    let parsed=match request::RunArguments::parse(&raw){
        Ok(parsed)=>parsed,
        Err(error)=>return usage_fault(args.language,&error),
    };
    if let Some(job)=env("SEMIO_SCHEDULED_JOB"){
        return inherited::run(&job,parsed,args.language,root,cwd,executable,env);
    }
    let submitted=submitted_at(&args.flags,session_store::now());
    let (token,ticket)=identifiers();
    let policy=Policy::from_host_policy(&serde_json::to_vec(&*super::checkout::served(root)?).ok()?).ok()?;
    let priority=env(Policy::priority_environment()).map(OsString::from);
    if let Err(error)=parsed.prepare(cwd,&token,priority.as_deref(),&policy,&|_|Ok(None)){return usage_fault(args.language,&error);}
    if !cfg!(any(target_os="linux",target_os="macos")){return None;}
    *reason="child";
    let child=Path::new(args.operands.get(1)?);
    if cwd.to_str().is_none(){return None;}
    let bound=child.is_absolute() && matches!(child.file_name().and_then(|v|v.to_str()),Some("repo"|"repo.exe"))
        && fs::canonicalize(child).is_ok_and(|path|fs::canonicalize(executable).is_ok_and(|own|own==path));
    *reason="nested-or-switched-off";
    let host=&host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let setting=|key:&str|env(host[key].as_str()?);
    if setting("grantEnvironment").is_some_and(|id|!id.is_empty()) || setting("handoverEnvironment").is_some_and(|id|!id.is_empty()) || setting("switchEnvironment").as_deref()==Some("off"){return None;}
    *reason="directory";
    let directory=host_capacity::directory(env)?;
    *reason="ledger";
    LedgerTransaction::initialize(&directory).ok()?;
    *reason="scheduler";
    scheduler::environment_supported()?;
    *reason="disk";
    if !bound && !super::disk_admission::supports_child(root,&directory,cwd,child.as_os_str()){return None;}
    *reason="workspace";
    if let Err(code)=runtime.prepare_workspace(root,registry,input.options,env)?{return Some(code);}
    let mut command=Command::new(executable);
    runtime.configure_build_executable(&mut command,executable);
    if !bound {
        *reason="program";
        if let Err(code)=runtime.configure_capacity_program(&mut command,root,registry,executable.parent()?,input.options,env)?{return Some(code);}
    }
    *reason="session";
    let session=session_store::scheduled_session(cwd,env,semio_framework_repo_workspace::spawn_command).ok()?;
    let wire=json!({"version":1,"parentPid":std::process::id(),"id":token,"address":session.address,"weight":session.weight,
        "language":args.language,"scheduler":{"id":ticket,"agent":session.agent_id,"options":args.flags}});
    let control=Control::create(&directory,&token).ok()?;
    if control.publish(&wire).is_err(){return None;}
    let (session_key,address)=session.child_environment();
    command.arg(scheduled_run::protocol("worker")).arg(&control.0).args(flags).args(args.operands).current_dir(cwd)
        .env("SEMIO_WORKSPACE_ROOT",root).env("SEMIO_LANGUAGE",args.language)
        .env(session_key,address).env(host["directoryEnvironment"].as_str()?,&directory);
    let record=Run::start_build(root,input.arguments,env);
    if let Some(record)=&record{record.command_environment(&mut command);}
    let _profile=semio_framework_repo_profile::enter("capacity.native.supervisor",None);
    let code=owned_child::run(command,record);
    if code==scheduled_run::number("preemptedExit") as i32{eprintln!("{}",retry_advice(submitted));}
    Some(code)
}

fn submitted_at(flags:&[String],now:u64)->u64{
    let mut words=flags.iter().map(String::as_str);
    while let Some(word)=words.next(){
        let value=if word=="--queued-since"{words.next()}else{word.strip_prefix("--queued-since=")};
        if let Some(parsed)=value.and_then(|value|value.parse().ok()){return parsed;}
    }
    now
}

fn retry_advice(submitted:u64)->String{scheduled_run::protocol("retryAdvice").replace("{submitted}",&submitted.to_string())}

#[cfg(test)]
#[test]
fn preempted_run_advises_its_original_submission_time(){
    let corpus:Value=serde_json::from_str(include_str!("🧪️tests/retry-advice.json")).unwrap();
    assert_eq!(corpus["preemptedExit"].as_u64(),Some(scheduled_run::number("preemptedExit")));
    let now=corpus["now"].as_u64().unwrap();
    for case in corpus["cases"].as_array().unwrap(){
        let flags:Vec<String>=case["flags"].as_array().unwrap().iter().map(|flag|flag.as_str().unwrap().to_owned()).collect();
        let submitted=submitted_at(&flags,now);
        assert_eq!(submitted,case["submitted"].as_u64().unwrap());
        assert_eq!(retry_advice(submitted),case["advice"].as_str().unwrap());
    }
}
