//! 🚧️ The source-boundary check of the native `repo cargo` verb: the Rust twin of the TypeScript early check, measuring the closure of every selected crate with the counter of the compiler admission (authored files, bytes and active lines, embedded data apart) before the compiler is dispatched.
//! @see 🧬️schema/🔣️.json

use super::{crates::{self,Crates},report,rust_closure};
use serde_json::{Value,json};
use std::{collections::HashSet,path::{Component,Path,PathBuf},sync::LazyLock};

const POLICY_PATH:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🚧️boundary/🔣️.json";
const CACHE_PATH:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json";
static COMPILED:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("🔣️.json")).unwrap());
static CACHE:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../../../⚡️caching/🔣️policy.json")).unwrap());

/// 🚦️ What a crate over its boundary does: `Refuse` stops the Cargo command, `Report` prints the finding and lets it run.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Enforcement {Refuse,Report}

/// 📜️ The boundary policy: the enforcement switch, the warning share and the verbs and flags that select compilation entries, read from the checkout so a flipped switch needs no install.
pub struct Policy {pub enforcement:Enforcement,warn:u64,embedded:(u64,u64),verbs:Vec<String>,tests:Vec<String>,all:Vec<String>,benches:Vec<String>}

fn words(value:&Value)->Vec<String>{value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}

impl Policy {
    fn from(value:&Value)->Option<Self>{
        let enforcement=match value["enforcement"].as_str()?{"report"=>Enforcement::Report,_=>Enforcement::Refuse};
        Some(Self{enforcement,warn:value["warnBasisPoints"].as_u64()?,embedded:(value["embedded"]["files"].as_u64()?,value["embedded"]["bytes"].as_u64()?),
            verbs:words(&value["verbs"]),tests:words(&value["testVerbs"]),all:words(&value["allTargetsVerbs"]),benches:words(&value["benchVerbs"])})
    }

    /// 📖️ The policy of the checkout, else the one compiled in.
    pub fn load(root:&Path)->Self{
        std::fs::read_to_string(root.join(POLICY_PATH)).ok().and_then(|text|serde_json::from_str::<Value>(&text).ok()).and_then(|value|Self::from(&value))
            .or_else(||Self::from(&COMPILED)).expect("the compiled boundary policy is valid")
    }
}

/// 🎯️ The packages a Cargo command names with `-p <name>`, `-p<name>`, `--package <name>` or `--package=<name>`, in order.
pub fn packages(args:&[String])->Vec<String>{
    let mut names=Vec::new();
    for (at,arg) in args.iter().enumerate(){
        if arg=="--"{break;}
        if arg=="-p"||arg=="--package"{if let Some(next)=args.get(at+1){names.push(next.clone());}}
        else if let Some(name)=arg.strip_prefix("--package="){names.push(name.to_owned());}
        else if arg.starts_with("-p")&&arg.len()>2&&!arg.starts_with("--"){names.push(arg[2..].to_owned());}
    }
    names
}

/// 🧱️ The compilation entries a Cargo command builds: library, binaries and build script for every compiling verb, the test harnesses for the test verbs and `--tests`, examples and benches for their flags, everything for `--all-targets` and the verbs that imply it; none for a verb that compiles nothing.
pub fn kinds(policy:&Policy,args:&[String])->Option<Vec<&'static str>>{
    let verb=args.first().map_or("",String::as_str);
    if !policy.verbs.iter().any(|known|known==verb){return None;}
    let end=args.iter().position(|arg|arg=="--").unwrap_or(args.len());
    let flag=|name:&str|args[..end].iter().any(|arg|arg==name);
    let all=flag("--all-targets")||policy.all.iter().any(|known|known==verb);
    let mut kinds=vec!["lib","bin","build"];
    if all||policy.tests.iter().any(|known|known==verb)||flag("--tests"){kinds.extend(["lib-test","test"]);}
    if all||flag("--examples"){kinds.push("example");}
    if all||policy.benches.iter().any(|known|known==verb)||flag("--benches"){kinds.push("bench");}
    Some(kinds)
}

/// 🔢️ The largest closure of a crate on every axis, as the TypeScript counter reports it.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Counts {pub files:u64,pub bytes:u64,pub lines:u64,pub embedded_files:u64,pub embedded_bytes:u64}

impl Counts {
    fn largest(self,other:Self)->Self{
        Self{files:self.files.max(other.files),bytes:self.bytes.max(other.bytes),lines:self.lines.max(other.lines),
            embedded_files:self.embedded_files.max(other.embedded_files),embedded_bytes:self.embedded_bytes.max(other.embedded_bytes)}
    }
}

/// 🛡️ The authored limits that apply to a crate.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Limits {pub files:u64,pub bytes:u64,pub lines:u64}

fn repository(root:&Path)->Option<Limits>{
    let live=std::fs::read_to_string(root.join(CACHE_PATH)).ok().and_then(|text|serde_json::from_str::<Value>(&text).ok());
    let boundary=&live.as_ref().unwrap_or(&CACHE)["storage"]["sourceBoundary"];
    Some(Limits{files:boundary["maxSourceFiles"].as_u64()?,bytes:boundary["maxSourceBytes"].as_u64()?,lines:boundary["maxActiveLines"].as_u64()?})
}

/// 📏️ Measures the largest closure of the entries of one crate through the shared closure walker; none for a crate none of whose entries can be read.
fn measure(root:&Path,value:&crates::Crate,kinds:&[&str],cancelled:&dyn Fn()->bool)->Option<Counts>{
    let mut best:Option<Counts>=None;
    crates::walk(root,value,Some(kinds),false,cancelled,&mut |_,_,_,files|{
        let mut counts=Counts::default();
        for row in files.values(){
            if row.embedded{counts.embedded_files+=1;counts.embedded_bytes+=row.bytes as u64;}
            else{counts.files+=1;counts.bytes+=row.bytes as u64;counts.lines+=row.lines as u64;}
        }
        best=Some(best.map_or(counts,|known|known.largest(counts)));
    })?;
    best
}

fn excess(counts:Counts,limits:Limits,embedded:(u64,u64))->Vec<&'static str>{
    let mut over=Vec::new();
    if counts.files>limits.files{over.push("files");}
    if counts.bytes>limits.bytes{over.push("bytes");}
    if counts.lines>limits.lines{over.push("lines");}
    if counts.embedded_files>embedded.0||counts.embedded_bytes>embedded.1{over.push("embedded");}
    over
}

fn pressure(counts:Counts,limits:Limits,warn:u64)->Vec<(&'static str,u64,u64)>{
    [("files",counts.files,limits.files),("bytes",counts.bytes,limits.bytes),("lines",counts.lines,limits.lines)].into_iter()
        .filter(|&(_,observed,limit)|observed<=limit&&u128::from(observed)*10000>u128::from(limit)*u128::from(warn)).collect()
}

fn lexical(path:&Path)->PathBuf{
    let mut target=PathBuf::new();
    for part in path.components(){
        match part{Component::CurDir=>{},Component::ParentDir=>{target.pop();},other=>target.push(other)}
    }
    target
}

fn relative(root:&Path,path:&Path)->Option<String>{
    let inside=lexical(path);
    let inside=inside.strip_prefix(root).ok().map(Path::to_path_buf).or_else(||inside.canonicalize().ok().and_then(|real|real.strip_prefix(root).ok().map(Path::to_path_buf)))?;
    Some(inside.components().filter_map(|part|part.as_os_str().to_str()).collect::<Vec<_>>().join("/"))
}

/// 🎯️ The repository-relative manifests of the crates a command selects: the packages it names (through `resolve`), else the manifest of the working directory or `--manifest-path`; a workspace-wide command selects none that exists.
fn selected(root:&Path,cwd:&Path,args:&[String],resolve:&dyn Fn(&[String])->Vec<String>)->Vec<String>{
    let names=packages(args);
    if !names.is_empty(){return resolve(&names);}
    let flag=args.iter().position(|arg|arg=="--manifest-path"||arg.starts_with("--manifest-path="));
    let manifest=match flag{
        Some(at)=>cwd.join(args[at].strip_prefix("--manifest-path=").unwrap_or_else(||args.get(at+1).map_or("",String::as_str))),
        None=>cwd.join("Cargo.toml"),
    };
    relative(root,&manifest).into_iter().collect()
}

/// ⚖️ What the check found: the enforcement of the policy, one rendered line per crate over its boundary and one per count near it. Lines carry English and German, one after the other.
pub struct Verdict {pub enforcement:Enforcement,pub over:Vec<String>,pub near:Vec<String>}

impl Verdict {
    /// 🛑️ Whether the Cargo command must not start: a crate is over and the policy refuses.
    pub fn refused(&self)->bool{self.enforcement==Enforcement::Refuse&&!self.over.is_empty()}
}

fn both(key:&str,values:&Value)->String{format!("{} / {}",report::render("en",key,values),report::render("de",key,values))}

/// 🚧️ Measures every crate the Cargo words select and judges it against its boundary under the policy of the checkout. Commands that compile nothing, crates that cannot be read and workspace-wide commands pass untouched, as in the TypeScript check.
pub fn admit(root:&Path,cwd:&Path,args:&[String],resolve:&dyn Fn(&[String])->Vec<String>,cancelled:&dyn Fn()->bool)->Verdict{
    let policy=Policy::load(root);
    admit_with(root,cwd,args,&policy,repository(root),resolve,cancelled)
}

fn admit_with(root:&Path,cwd:&Path,args:&[String],policy:&Policy,base:Option<Limits>,resolve:&dyn Fn(&[String])->Vec<String>,cancelled:&dyn Fn()->bool)->Verdict{
    let mut verdict=Verdict{enforcement:policy.enforcement,over:Vec::new(),near:Vec::new()};
    let (Some(kinds),Some(base))=(kinds(policy,args),base)else{return verdict};
    let verb=args.first().map_or("",String::as_str);
    let mut loaded=Crates::new(root,cancelled);
    let mut seen=HashSet::new();
    for manifest in selected(root,cwd,args,resolve){
        if cancelled()||!seen.insert(manifest.clone()){continue;}
        let Some(value)=loaded.read(&manifest)else{continue};
        let Some(counts)=measure(root,&value,&kinds,cancelled)else{continue};
        let limits=Limits{files:base.files.min(value.own.files.unwrap_or(u64::MAX)),bytes:base.bytes.min(value.own.bytes.unwrap_or(u64::MAX)),lines:base.lines.min(value.own.lines.unwrap_or(u64::MAX))};
        let over=excess(counts,limits,policy.embedded);
        if !over.is_empty(){
            let key=if policy.enforcement==Enforcement::Refuse{"boundary.refused"}else{"boundary.reported"};
            verdict.over.push(both(key,&json!({"crate":value.name,"verb":verb,"over":over.join(", "),"kinds":kinds.join(", "),
                "files":counts.files,"maxFiles":limits.files,"bytes":counts.bytes,"maxBytes":limits.bytes,"lines":counts.lines,"maxLines":limits.lines,
                "embeddedFiles":counts.embedded_files,"maxEmbeddedFiles":policy.embedded.0,"embeddedBytes":counts.embedded_bytes,"maxEmbeddedBytes":policy.embedded.1})));
            continue;
        }
        for (count,observed,limit) in pressure(counts,limits,policy.warn){
            verdict.near.push(both("boundary.pressure",&json!({"crate":value.name,"count":count,"observed":observed,"limit":limit,"percent":observed*100/limit})));
        }
    }
    verdict
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture()->Value{serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
    fn strings(value:&Value)->Vec<String>{words(value)}
    fn scratch(name:&str)->PathBuf{std::env::temp_dir().canonicalize().unwrap().join(name)}

    #[test]
    fn the_compiled_policy_is_valid_and_reports_until_the_coordinator_flips_it(){
        let policy=Policy::from(&COMPILED).unwrap();
        assert_eq!(policy.enforcement,Enforcement::Report);
        assert_eq!(policy.embedded,(256,16777216));
        assert!(Policy::from(&json!({"version":1,"enforcement":"other","warnBasisPoints":9000,"embedded":{"files":1,"bytes":1}})).is_some_and(|policy|policy.enforcement==Enforcement::Refuse));
    }

    #[test]
    fn the_words_select_the_packages_and_entries_of_the_shared_vector(){
        let policy=Policy::from(&COMPILED).unwrap();
        for row in fixture()["words"].as_array().unwrap(){
            let args=strings(&row["args"]);
            assert_eq!(packages(&args),strings(&row["packages"]),"{}",row["name"]);
            let expected=row["kinds"].as_array().map(|kinds|kinds.iter().filter_map(Value::as_str).collect::<Vec<_>>());
            assert_eq!(kinds(&policy,&args),expected,"{}",row["name"]);
        }
    }

    #[test]
    fn the_shapes_count_and_judge_as_the_shared_vector_does(){
        let policy=Policy::from(&COMPILED).unwrap();
        let never=||false;
        for (index,shape) in fixture()["shapes"].as_array().unwrap().iter().enumerate(){
            let root=scratch(&format!("semio-boundary-{}-{index}",std::process::id()));
            let _=std::fs::remove_dir_all(&root);
            for (path,text) in shape["files"].as_object().unwrap(){
                std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
                std::fs::write(root.join(path),text.as_str().unwrap()).unwrap();
            }
            let args=strings(&shape["args"]);
            let kinds=kinds(&policy,&args).unwrap();
            let mut loaded=Crates::new(&root,&never);
            let value=loaded.read("c/Cargo.toml").unwrap();
            let counts=measure(&root,&value,&kinds,&never);
            let expected=shape["counts"].as_object().map(|row|Counts{files:row["files"].as_u64().unwrap(),bytes:row["bytes"].as_u64().unwrap(),lines:row["lines"].as_u64().unwrap(),
                embedded_files:row["embeddedFiles"].as_u64().unwrap(),embedded_bytes:row["embeddedBytes"].as_u64().unwrap()});
            assert_eq!(counts,expected,"{}",shape["name"]);
            if let Some(counts)=counts{
                let limits=Limits{files:shape["limits"]["maxSourceFiles"].as_u64().unwrap().min(value.own.files.unwrap_or(u64::MAX)),bytes:shape["limits"]["maxSourceBytes"].as_u64().unwrap().min(value.own.bytes.unwrap_or(u64::MAX)),
                    lines:shape["limits"]["maxActiveLines"].as_u64().unwrap().min(value.own.lines.unwrap_or(u64::MAX))};
                let ceiling=shape["embeddedCeiling"].as_object().map_or(policy.embedded,|row|(row["files"].as_u64().unwrap(),row["bytes"].as_u64().unwrap()));
                assert_eq!(excess(counts,limits,ceiling),strings(&shape["over"]),"{}",shape["name"]);
                let near:Vec<_>=pressure(counts,limits,policy.warn).into_iter().map(|row|row.0).collect();
                assert_eq!(near,strings(&shape["warnings"]),"{}",shape["name"]);
            }
            let _=std::fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn a_crate_over_its_boundary_is_refused_or_reported_by_the_switch_and_both_name_the_counts(){
        let root=scratch(&format!("semio-boundary-switch-{}",std::process::id()));
        let _=std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("c/src")).unwrap();
        std::fs::write(root.join("c/Cargo.toml"),"[package]\nname=\"switch\"\nversion=\"0.1.0\"\nedition=\"2021\"\n").unwrap();
        std::fs::write(root.join("c/src/lib.rs"),"mod a;\nmod b;\nmod d;\n").unwrap();
        for name in ["a","b","d"]{std::fs::write(root.join(format!("c/src/{name}.rs")),"pub fn f(){}\n").unwrap();}
        let limits=Some(Limits{files:2,bytes:1<<20,lines:1000});
        let never=||false;
        let resolve=|_:&[String]|Vec::new();
        let args=vec!["check".to_owned()];
        let mut policy=Policy::from(&COMPILED).unwrap();
        for (enforcement,key) in [(Enforcement::Report,"WARNING"),(Enforcement::Refuse,"REFUSED")]{
            policy.enforcement=enforcement;
            let verdict=admit_with(&root,&root.join("c"),&args,&policy,limits,&resolve,&never);
            assert_eq!(verdict.refused(),enforcement==Enforcement::Refuse);
            assert_eq!(verdict.over.len(),1);
            assert!(verdict.over[0].contains("switch")&&verdict.over[0].contains("4 of 2 files")&&verdict.over[0].contains(key),"{}",verdict.over[0]);
        }
        let none=admit_with(&root,&root.join("c"),&["metadata".to_owned()],&policy,limits,&resolve,&never);
        assert!(none.over.is_empty()&&none.near.is_empty());
        let _=std::fs::remove_dir_all(&root);
    }
}
