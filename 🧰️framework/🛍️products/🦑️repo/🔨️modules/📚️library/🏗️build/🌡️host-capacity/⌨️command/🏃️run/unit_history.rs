//! 🔭️ Binds compiler history observation to the public capacity request.
use crate::repo_cli::{machine_state,script_runtime,version};
use semio_framework_capacity_run_request as request;
use std::{ffi::OsString,path::Path,time::{Duration,Instant}};

pub(in super::super) fn observe(root:&Path,env:version::Environment<'_>,unit:&str,cancelled:&dyn Fn()->bool)->Result<Option<u64>,request::Error>{
    let budget=machine_state::path(root,[".cache","b"],env);
    let deadline=Instant::now()+Duration::from_millis(super::number("maximumHistoryMilliseconds"));
    let observed=semio_framework_repo_cache_store::observe_repository_compiler_peak(root,&budget,env,unit,deadline,cancelled,&|step|{
        semio_framework_repo_profile::mark("capacity.native.unit-history.read",Some(step));
    });
    if cancelled(){return Err(request::Error::Cancelled);}
    let learned=observed.ok().flatten();
    if learned.is_some(){semio_framework_repo_profile::mark("capacity.native.unit-history.learned",None);}
    Ok(learned)
}

pub(super) fn dispatch(args:&[OsString])->Option<i32>{
    if args.first()?!=super::protocol("historyWorker"){return None;}
    Some(semio_framework_repo_cache_store::compiler_peak_worker(args,|unit|{
        let env=|name:&str|std::env::var(name).ok();
        let start=version::start_directory(&env).ok()?;
        let root=version::required_root(&start).ok()?;
        if !super::super::unit_registry_holds(root){return None;}
        let stop=script_runtime::observe_cancellation()?;
        Some(observe(root,&env,unit,&stop))
    }))
}
