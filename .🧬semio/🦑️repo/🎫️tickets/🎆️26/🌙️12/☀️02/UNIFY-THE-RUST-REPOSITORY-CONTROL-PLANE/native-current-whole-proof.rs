//! 🗺️ Exercises the actual admitted graph projection and Diagnostics owner without the CLI link.

use semio_framework_repo_library_build_graph::{projection::current,public_catalogue};
use std::{io::Write, path::PathBuf, time::{Duration,Instant}};

fn main() -> Result<(),String> {
    let mut args=std::env::args_os().skip(1);
    let workspace=PathBuf::from(args.next().ok_or("workspace")?);
    let budget=PathBuf::from(args.next().ok_or("budget")?);
    let name=args.next();
    let env=|name:&str|std::env::var(name).ok();
    let stopped=||false;
    let progress=|stage:&str|eprintln!("{stage}");
    let backend=public_catalogue::storage_backend(&workspace,&env,&stopped).ok_or("current storage declaration")?;
    let deadline=Instant::now()+Duration::from_secs(8);
    let graph=current::read(&workspace,&budget,backend,deadline,&stopped,&progress).map_err(|why|format!("{why:?}"))?;
    if let Some(name)=name {
        let name=name.to_str().ok_or("report name")?;
        let written=current::publish_existing_report(&workspace,&budget,backend,name,graph.document.as_bytes(),deadline,&stopped,&progress)
            .map_err(|failure|format!("{failure:?}"))?;
        println!("{}",written.display());
    } else {
        std::io::stdout().write_all(graph.document.as_bytes()).map_err(|e|e.to_string())?;
    }
    Ok(())
}
