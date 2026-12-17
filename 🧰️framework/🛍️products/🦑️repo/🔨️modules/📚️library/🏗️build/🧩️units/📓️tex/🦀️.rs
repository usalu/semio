//! 📓️ Plans TeX document units from the authored source inventory.

use super::{normalize,directory,tex_policy};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

const COMMANDS: [&str;12] = ["input","include","subfile","bibliography","addbibresource",
    "includegraphics","usepackage","documentclass","externaldocument","RequirePackage","LoadClass","LoadClassWithOptions"];
const CLASS: usize = 7;

fn check(cancelled: &dyn Fn() -> bool) -> Result<(),i32> {
    if cancelled() { Err(130) } else { Ok(()) }
}

fn whitespace(c: char) -> bool { (c.is_whitespace() && c!='\u{85}') || c=='\u{feff}' }

fn strip_comments(text: &str, cancelled: &dyn Fn() -> bool) -> Result<String,i32> {
    let mut clean = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        check(cancelled)?;
        let body=line.strip_suffix('\n').unwrap_or(line);
        let boundary=body.rfind(['\r','\u{2028}','\u{2029}']).map_or(0,|index|index+1);
        let mut escapes=0;
        let mut stop=body.len();
        for (index,byte) in body.bytes().enumerate() {
            if index%65536==0 { check(cancelled)?; }
            if byte==b'%' && index>=boundary && escapes%2==0 {
                stop=index;
                break;
            }
            if byte==b'\\' { escapes+=1; } else { escapes=0; }
        }
        clean.push_str(&body[..stop]);
        if body.len()<line.len() { clean.push('\n'); }
    }
    Ok(clean)
}

fn argument(tail: &str) -> Option<(&str, usize)> {
    let mut argument = tail.trim_start_matches(whitespace);
    if let Some(options) = argument.strip_prefix('[') {
        argument = options.split_once(']')?.1.trim_start_matches(whitespace);
    }
    let body = argument.strip_prefix('{')?;
    let end = body.find(['{','}'])?;
    if body.as_bytes()[end]!=b'}' { return None; }
    Some((body[..end].trim_matches(whitespace),tail.len()-body.len()+end+1))
}

#[derive(Default)]
struct References {
    inputs: Vec<String>,
    bibliography: Vec<String>,
    graphics: Vec<String>,
    packages: Vec<String>,
    classes: Vec<String>,
    external: Vec<String>,
    document: bool,
}

fn split(target: &mut Vec<String>, value: &str) {
    target.extend(value.split(',').map(|part|part.trim_matches(whitespace))
        .filter(|part|!part.is_empty()).map(str::to_owned));
}

fn scan(text: &str, cancelled: &dyn Fn() -> bool) -> Result<References,i32> {
    let clean=strip_comments(text,cancelled)?;
    let mut result=References::default();
    let mut consumed=[0;COMMANDS.len()];
    for (start,_) in clean.match_indices('\\') {
        check(cancelled)?;
        let head=start+1;
        let source=&clean[head..];
        for (index,name) in COMMANDS.iter().enumerate() {
            let Some(tail)=source.strip_prefix(name) else { continue; };
            if index==CLASS && !tail.as_bytes().first().is_some_and(|byte|byte.is_ascii_alphanumeric() || *byte==b'_') {
                result.document=true;
            }
            if start<consumed[index] { continue; }
            let Some((arg,length))=argument(tail) else { continue; };
            consumed[index]=head+name.len()+length;
            match index {
                0..=2 => result.inputs.push(arg.to_owned()),
                3 => split(&mut result.bibliography,arg),
                4 => result.bibliography.push(arg.to_owned()),
                5 => result.graphics.push(arg.to_owned()),
                6|9 => split(&mut result.packages,arg),
                CLASS|10|11 => result.classes.push(arg.to_owned()),
                _ => result.external.push(arg.to_owned()),
            }
        }
    }
    Ok(result)
}

fn resolve<'a>(files: &'a HashSet<String>, directory: &str, main: &str, name: &str, extensions: &[&str]) -> Option<&'a str> {
    for base in [directory,main] {
        for extension in extensions {
            if let Some(file)=files.get(&normalize(base,name,extension)) { return Some(file); }
        }
    }
    None
}

fn insert<'a>(files: &'a HashSet<String>, chosen: &mut BTreeSet<&'a str>, directory: &str, main: &str, inputs: &[String], extensions: &[&str], cancelled: &dyn Fn() -> bool) -> Result<(),i32> {
    for name in inputs {
        check(cancelled)?;
        if let Some(file)=resolve(files,directory,main,name,extensions) { chosen.insert(file); }
    }
    Ok(())
}

pub(super) fn plan(
    files: Vec<String>, mut read: impl FnMut(&str) -> Result<String,i32>, toolchain: &str, cancelled: &dyn Fn() -> bool,
) -> Result<(Value,Value,usize),i32> {
    let files=files.into_iter().collect::<HashSet<_>>();
    let mut refs=HashMap::new();
    let mut mains=Vec::new();
    for file in files.iter().filter(|file|file.ends_with(".tex")) {
        check(cancelled)?;
        let references=scan(&read(file)?,cancelled)?;
        if references.document { mains.push(file.as_str()); }
        refs.insert(file.as_str(),references);
    }
    mains.sort_unstable();
    let by_stem=mains.iter().enumerate().map(|(index,main)|(main.strip_suffix(".tex").unwrap(),index)).collect::<HashMap<_,_>>();
    let mut units=Vec::new();
    let mut graph_edges=Vec::new();
    let mut total=0;
    for main in mains {
        check(cancelled)?;
        let base=directory(main);
        let id=format!("tex:{}",main.strip_suffix(".tex").unwrap());
        let mut inputs=BTreeSet::new();
        let mut dependencies=BTreeMap::new();
        let mut seen=HashSet::from([main]);
        let mut queue=vec![main];
        while let Some(file)=queue.pop() {
            check(cancelled)?;
            if let std::collections::hash_map::Entry::Vacant(slot)=refs.entry(file) {
                slot.insert(scan(&read(file)?,cancelled)?);
            }
            let local=directory(file);
            let resolved=&refs[file];
            for (names,extensions) in [(&resolved.inputs,&["",".tex"][..]),(&resolved.packages,&[".sty"]),(&resolved.classes,&[".cls"])] {
                for name in names {
                    check(cancelled)?;
                    if let Some(next)=resolve(&files,local,base,name,extensions).filter(|next|seen.insert(*next)) {
                        inputs.insert(next);
                        queue.push(next);
                    }
                }
            }
            insert(&files,&mut inputs,local,base,&resolved.bibliography,&["",".bib"],cancelled)?;
            insert(&files,&mut inputs,local,base,&resolved.graphics,&["",".pdf",".png",".jpg",".jpeg",".eps",".svg"],cancelled)?;
            for name in &resolved.external {
                check(cancelled)?;
                let stem=normalize(base,name,"");
                if let Some(index)=by_stem.get(stem.as_str()).filter(|_|main.strip_suffix(".tex")!=Some(stem.as_str())) {
                    dependencies.insert(format!("tex:{stem}"),*index);
                }
            }
        }
        let stem=main.rsplit('/').next().unwrap().strip_suffix(".tex").unwrap();
        graph_edges.push(dependencies.values().copied().collect::<Vec<_>>());
        total+=dependencies.len();
        let dependencies=dependencies.keys().map(|unit|json!({"unit":unit,"use":"interface"})).collect::<Vec<_>>();
        let mut argv=tex_policy::arguments(main,"{out}");
        argv.insert(0,tex_policy::rules()["toolAlias"].as_str().unwrap().into());
        let mut env=BTreeMap::from(tex_policy::environment());
        env.insert("SEMIO_TEX_STEM",stem);
        units.push(json!({"id":id,"language":"tex","kind":"document","label":main,"sources":[main],
            "inputs":inputs,"dependencies":dependencies,"externals":[],"interface":{"kind":tex_policy::rules()["interface"]},"outputs":[format!("{stem}.pdf")],
            "toolchain":{"id":toolchain,"parts":[]},"action":{"argv":argv,"env":env}}));
    }
    Ok((json!({"version":1,"units":units}),json!(graph_edges),total))
}
