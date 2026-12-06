#![allow(dead_code,unused_imports)]
mod limits {
    use serde_json::Value;
    use std::{collections::HashMap,path::Path,sync::LazyLock};
    pub use semio_framework_repo_limits_inventory as inventory;
    pub use semio_framework_rust_syntax as rust_syntax;
    pub use semio_framework_toml_syntax as toml;
    pub mod store_gate {pub(super) use semio_framework_store_gate::{deadline, probe, probe_observed, read_bounded, read_observed};}
    static POLICY:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔣️.json")).unwrap());
    pub fn policy()->&'static Value {&POLICY}
    #[path="/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⌨️command/📋️report/🦀️.rs"] mod report;
    #[path="/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⌨️command/📈️peaks/🦀️.rs"] mod peaks;
    #[path="/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔒️lock/🦀️.rs"] mod cargo_locks;
    #[path="/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🧾️rust-source/🦀️.rs"] mod rust_source;
    #[path="/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔁️retire-cold/🦀️.rs"] mod derive;
    #[path="/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🐞️probes/🦀️.rs"] mod rust_probes;
    #[path="/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🦀️.rs"] mod rust_closure;
    #[path="/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🦀️.rs"] mod crates;

    pub fn run(root:&Path,args:&[String])->Option<Value>{
        let canonical=root.canonicalize().ok()?;
        let cancelled=||false;
        let all=args.iter().any(|arg|arg=="--all");
        let strict=args.iter().any(|arg|arg=="--strict");
        let mut selected:Vec<String>=Vec::new();
        if all{selected.extend(policy()["roots"].as_array()?.iter().filter_map(Value::as_str).filter(|path|canonical.join(path).exists()).map(str::to_owned));}
        for arg in args{if !arg.starts_with("--"){selected.push(inventory::relative(arg)?);}}
        let authored=crates::authored(&canonical)?;
        let source=inventory::collect_progress(&canonical,&selected.iter().map(String::as_str).collect::<Vec<_>>(),report::number(&policy()["limits"]["maximumFiles"]) as usize,&cancelled,&mut |_|{}).ok()?;
        let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64;
        let observations=peaks::merge_telemetry(&canonical,now,HashMap::new(),&cancelled)?;
        let value=report::measure(&canonical,&source,observations,&authored,1,&cancelled,&mut |_|{},&mut |_,_|{})?;
        let code=i32::from(report::number(&value["counts"]["over"])>0||strict&&report::number(&value["counts"]["near"])>0);
        Some(serde_json::json!({"code":code,"report":value}))
    }
}

fn main(){
    let args:Vec<String>=std::env::args().skip(1).collect();
    let root=std::path::PathBuf::from(&args[0]);
    match limits::run(&root,&args[1..]){Some(value)=>println!("{}",serde_json::to_string(&value).unwrap()),None=>{eprintln!("refused");std::process::exit(3);}}
}
