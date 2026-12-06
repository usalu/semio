//! 📥️ Connects the registered capture with its Run and physical child custody.

use super::{capacity_observation,namespace,process,Run};
use semio_framework_repo_library_build_unit_exec::tool_capture::{Evidence,Stage,SCHEMA,SCHEMA_PATH,progress,publish};
pub(super) use semio_framework_repo_library_build_unit_exec::tool_capture::Prepared;
use std::{cell::Cell,path::Path,process::Command};
use semio_framework_capacity_run_request::cargo::{CargoChild,Environment};

pub(super) fn supports(root:&Path)->bool{
    namespace::bounded_file(&root.join(SCHEMA_PATH),SCHEMA.len() as u64+1).is_some_and(|bytes|bytes==SCHEMA.as_bytes())
}

pub(super) fn run(prepared:Prepared,command:Command,expected:Option<(&str,bool)>,mut record:Option<Run>,cancelled:&(dyn Fn()->bool+Sync))->i32{
    let settled=capture(prepared,command,expected,record.as_ref(),cancelled,&Cell::new(1),|_,_|Ok(()));
    let code=publish(if cancelled(){Err(130)}else{Ok(settled)},|bytes|{if let Some(run)=&mut record{run.copy(bytes);}});
    if let Some(run)=record{run.finish(code);}
    code
}

pub(super) fn run_admitted(prepared:Prepared,command:Command,expected:Option<(&str,bool)>,mut record:Option<Run>,
    admission:capacity_observation::ToolAdmission,mut cargo:Option<CargoChild>)->i32{
    let jobs_environment=prepared.jobs_environment(expected.is_some());
    let published=std::cell::Cell::new(false);
    let settled=admission.run_scoped(command,|command,scope|{
        let status=Cell::new(1);
        let mut environment=None;
        let result=capture(prepared,command,expected,record.as_ref(),&||scope.stop().is_some(),&status,|child,stage|{
            let jobs=scope.prepare(child).map_err(|error|format!("{error:?}"))?;
            if cargo.is_some(){
                if environment.is_none(){environment=Some(Environment::for_command(child,jobs).map_err(|error|error.to_string())?);}
                environment.as_ref().expect("Cargo environment").apply(child);
                if matches!(stage,Stage::Main){cargo.take().expect("Cargo arguments").arguments(child,jobs);}
            }
            if let Some(name)=jobs_environment{child.env(name,jobs.to_string());}
            if !published.replace(true){semio_framework_repo_profile::mark("tools.exec.native-admitted",None);}
            Ok(())
        });
        let code=if result.is_ok(){status.get()}else{1};
        (result,code)
    });
    let code=publish(settled,|bytes|{if let Some(run)=&mut record{run.copy(bytes);}});
    if let Some(run)=record{run.finish(code);}
    code
}

fn capture(prepared:Prepared,command:Command,expected:Option<(&str,bool)>,record:Option<&Run>,
    cancelled:&(dyn Fn()->bool+Sync),status:&Cell<i32>,mut configure:impl FnMut(&mut Command,Stage)->Result<(),String>)->Result<String,String>{
    let mut report=progress(prepared.message("running"),|message|eprintln!("{message}"));
    prepared.capture(command,expected,|mut child,stage|{
        if let Some(record)=record{record.command_environment(&mut child);}
        configure(&mut child,stage)?;
        let (timeout,limit)=stage.limits();
        let result=process::capture_tool_receipt(child,timeout,limit,cancelled,&mut report).map_err(|error|error.to_string())?;
        if matches!(stage,Stage::Main) && result.child_signal.is_none() && !result.timed_out {status.set(result.exit.unwrap_or(1));}
        Ok(Evidence{exit:result.exit,child_signal:result.child_signal,timed_out:result.timed_out,
            stdout:result.stdout,stderr:result.stderr,overflow:result.overflow})
    })
}
