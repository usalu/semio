//! 🧪️ Runs the real cache status crate against the physical checkout before a full CLI link is available.

use semio_framework_repo_cache_status::{parse,run,Outcome};

fn main() {
    let mut args=std::env::args().skip(1);
    let root=std::path::PathBuf::from(args.next().unwrap());
    let language=args.next().unwrap();
    let arguments:Vec<String>=args.collect();
    let request=parse(&arguments).unwrap().unwrap();
    let home=std::env::home_dir().unwrap();
    match run(&root,&home,&request,&language,&||false) {
        Outcome::Output(out)=>println!("{out}"),
        Outcome::Refused(message)|Outcome::Cancelled(message)=>{eprintln!("{message}");std::process::exit(1)},
        Outcome::Unavailable=>{eprintln!("Physical status inputs unavailable");std::process::exit(77)},
    }
}
