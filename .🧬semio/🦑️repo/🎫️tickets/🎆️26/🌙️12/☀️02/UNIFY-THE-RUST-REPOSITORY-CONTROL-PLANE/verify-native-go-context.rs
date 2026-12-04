use semio_framework_repo_library_build_unit_exec::go;
use std::{collections::BTreeMap,path::Path,process::Command};

fn main() -> Result<(), i32> {
    let args=std::env::args().skip(1).collect::<Vec<_>>();
    let root=Path::new(&args[0]);
    let scope=Path::new(&args[1]);
    let go=&args[2];
    let (version,binding)=(&args[3],&args[4]);
    let observe=|directory:&Path,tail:&[String],environment:&BTreeMap<&str,&str>,_:&str|{
        let result=Command::new(go).args(tail).envs(environment).current_dir(directory).output().map_err(|_|2)?;
        let output=String::from_utf8_lossy(&result.stdout).into_owned();
        eprintln!("{} {}",output,String::from_utf8_lossy(&result.stderr));
        Ok((result.status.success(),output))
    };
    let files=["go.mod","🏛️core/🐹️.go","🐹️.go"].map(str::to_owned).to_vec();
    let result=go::context::prepare(root,scope,files,None,version,binding,Path::new(go),&observe,&||false)?;
    println!("{:?} {}",result.files,result.request);
    Ok(())
}
