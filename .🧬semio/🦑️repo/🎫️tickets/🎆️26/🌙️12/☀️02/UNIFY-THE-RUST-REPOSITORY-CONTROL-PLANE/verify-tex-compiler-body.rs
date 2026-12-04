//! 🧪️ Runs the unit action against an independent pinned compiler proof port.

use semio_framework_repo_library_build_unit_exec as unit;
use std::path::Path;
use std::process::{Command,ExitCode};

fn compile(program:&str,cwd:&Path,tail:&[String],version:&str,env:&[(&str,&str)])->Result<(bool,String),i32>{
    let probe=Command::new(program).arg("--version").current_dir(cwd).envs(env.iter().copied()).output().map_err(|_|2)?;
    if !probe.status.success()||String::from_utf8_lossy(&probe.stdout).trim()!=version{
        eprintln!("Compiler version refusal: {} {}",String::from_utf8_lossy(&probe.stdout),String::from_utf8_lossy(&probe.stderr));
        return Err(2);
    }
    let output=Command::new(program).args(tail).envs(env.iter().copied()).current_dir(cwd).output().map_err(|_|2)?;
    let mut diagnostic=String::from_utf8_lossy(&output.stdout).into_owned();
    diagnostic.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok((output.status.success(),diagnostic))
}

fn run()->Result<bool,i32>{
    let words=std::env::args().skip(1).collect::<Vec<_>>();
    let [anchor,program,arguments @ ..]=words.as_slice()else{return Err(2);};
    let options=unit::arguments(arguments).ok_or(2)?;
    let action=unit::prepare(Path::new(anchor),options,"en",&||false,&|unit|eprintln!("Compiler proof started {unit}"),&unit::Runners{
        python:&|_,_,_,_|Err(2),go:&|_,_,_,_|Err(2),cpp:&|_,_,_,_|Err(2),
        dotnet:&|cwd,tail,env,version|compile(program,cwd,tail,version,&env.iter().map(|(key,value)|(*key,value.as_str())).collect::<Vec<_>>()),
        tex:&|cwd,tail,version|compile(program,cwd,tail,version,&unit::tex::environment()),
    })?;
    action.publish(&||false)?;
    println!("{}",action.message);
    if !action.diagnostics.is_empty(){eprintln!("{}",action.diagnostics);}
    Ok(action.success)
}

fn main()->ExitCode{
    match run(){Ok(true)=>ExitCode::SUCCESS,Ok(false)=>ExitCode::FAILURE,Err(code)=>ExitCode::from(code as u8)}
}
