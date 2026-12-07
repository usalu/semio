//! 🎛️ Owns the native run record and the private child that holds the scheduler and capacity grants.
use super::{host_capacity,inherited,scheduled_run,session_store,POLICY};
use crate::repo_cli::{entrypoint::RuntimeArguments,owned_child,run_record::Run,scheduler,script_runtime,version};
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

fn arguments<'a>(input:&RuntimeArguments<'_>,root:&Path,registry:&'a Value,env:version::Environment<'_>)->Option<Arguments<'a>>{
    let (head,tail)=input.options.split_at(input.options.iter().position(|v|v=="--").unwrap_or(input.options.len()));
    let mut words=head.iter().map(String::as_str);
    let mut options=Vec::new();
    while let Some(word)=words.next(){
        match word{
            "--lang"=>{if !matches!(words.next(),Some("en"|"de")){return None;}},
            "--lang=en"|"--lang=de"=>{},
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

pub(super) fn usage_fault(root:&Path,language:&str,error:&request::Error)->Option<i32>{
    const CONTRACT:&str="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🧬️schema/🔣️.json";
    let message=error.usage_message(language)?;
    let source=crate::repo_cli::lease_status::snapshot::document(&root.join(CONTRACT))?;
    if !request::Error::contract_matches(&source) || !super::policy_holds(root){return None;}
    if matches!(error,request::Error::InvalidUnit) && !super::unit_registry_holds(root){return None;}
    semio_framework_repo_profile::mark("capacity.native.usage",Some("run"));
    eprintln!("{message}");
    Some(1)
}

pub(crate) fn try_run(input:&RuntimeArguments<'_>,root:&Path,cwd:&Path,executable:&Path,registry:&Value,env:version::Environment<'_>)->Option<i32>{
    let args=arguments(input,root,registry,env)?;
    let flags:Vec<OsString>=args.flags.iter().map(OsString::from).collect();
    let raw:Vec<_>=flags.iter().chain(&args.operands).cloned().collect();
    let parsed=match request::RunArguments::parse(&raw){
        Ok(parsed)=>parsed,
        Err(error)=>return usage_fault(root,args.language,&error),
    };
    if let Some(job)=env("SEMIO_SCHEDULED_JOB"){
        return inherited::run(&job,parsed,args.language,root,cwd,executable,env);
    }
    let (token,ticket)=identifiers();
    let policy=Policy::from_host_policy(&serde_json::to_vec(&POLICY["hostCapacity"]).ok()?).ok()?;
    let priority=env(Policy::priority_environment()).map(OsString::from);
    let prepared=match parsed.prepare(cwd,&token,priority.as_deref(),&policy,&|_|Ok(None)){
        Ok(prepared)=>prepared,
        Err(error)=>return usage_fault(root,args.language,&error),
    };
    if !cfg!(any(target_os="linux",target_os="macos")){return None;}
    let child=Path::new(args.operands.get(1)?);
    if cwd.to_str().is_none(){return None;}
    let bound=child.is_absolute() && matches!(child.file_name().and_then(|v|v.to_str()),Some("repo"|"repo.exe"))
        && fs::canonicalize(child).is_ok_and(|path|fs::canonicalize(executable).is_ok_and(|own|own==path));
    if !super::unit_policy_holds(root,&prepared){return None;}
    let host=&host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let setting=|key:&str|env(host[key].as_str()?);
    if setting("grantEnvironment").is_some_and(|id|!id.is_empty()) || setting("handoverEnvironment").is_some_and(|id|!id.is_empty()) || setting("switchEnvironment").as_deref()==Some("off"){return None;}
    let directory=host_capacity::directory(env)?;
    if !LedgerTransaction::recognizes(&directory).ok()? || !semio_framework_repo_scheduler_identity::supports(root){return None;}
    scheduler::supports(root,env)?;
    if let Err(code)=script_runtime::prepare_workspace(root,registry,input.options,env,false)?{return Some(code);}
    let mut command=Command::new(executable);
    script_runtime::configure_build_executable(&mut command,executable);
    if !bound {
        if !super::disk_admission::supports_child(root,&directory,cwd,child.as_os_str()){return None;}
        if let Err(code)=script_runtime::configure_capacity_program(&mut command,root,registry,executable.parent()?,input.options,env)?{return Some(code);}
    }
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
    Some(owned_child::run(command,record))
}
