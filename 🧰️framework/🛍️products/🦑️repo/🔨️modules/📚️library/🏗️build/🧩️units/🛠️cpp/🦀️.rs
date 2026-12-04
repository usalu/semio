//! 🛠️ Projects admitted CMake targets and their physically selected header closure.

use super::{directory,normalize,unavailable};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,HashMap,HashSet};

fn check(cancelled:&dyn Fn()->bool)->Result<(),i32>{
    if cancelled(){Err(130)}else{Ok(())}
}

fn strings(value:&Value)->impl Iterator<Item=&str> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str)
}

fn header(path:&str)->bool{
    path.rsplit_once('.').is_some_and(|(_,part)|matches!(part.to_ascii_lowercase().as_str(),"h"|"hh"|"hpp"|"hxx"|"h++"|"inl"|"ipp"|"tpp"))
}

fn directive(line:&str)->Option<&str>{
    let tail=line.trim_start().strip_prefix('#')?.trim_start();
    tail.strip_prefix("include").or_else(||tail.strip_prefix("import")).map(str::trim_start)
}

fn includes(text:&str,cancelled:&dyn Fn()->bool)->Result<Vec<(String,bool)>,i32>{
    let mut clean=String::new();
    let mut rest=text;
    let mut steps=0usize;
    while !rest.is_empty(){
        if steps%65536==0 {check(cancelled)?;}
        steps+=1;
        if rest.starts_with("//"){
            rest=rest.find('\n').map_or("",|index|&rest[index..]);
        }else if let Some(after)=rest.strip_prefix("/*"){
            let stop=after.find("*/").map_or(rest.len(),|index|index+4);
            for ch in rest[..stop].chars(){clean.push(if ch=='\n'{'\n'}else{' '});}
            rest=&rest[stop..];
        }else if rest.starts_with('"')&&clean.rsplit('\n').next().and_then(|line|line.rsplit_once('#')).is_some_and(|(_,tail)|matches!(tail.trim(),"include"|"import")){
            let end=rest[1..].find('"').map_or(rest.len(),|index|index+2);
            clean.push_str(&rest[..end]);
            rest=&rest[end..];
        }else{
            let ch=rest.chars().next().unwrap();
            clean.push(ch);
            rest=&rest[ch.len_utf8()..];
        }
    }
    let mut found=Vec::new();
    for line in clean.split('\n'){
        check(cancelled)?;
        let Some(tail)=directive(line) else{continue;};
        let (body,system)=if let Some(body)=tail.strip_prefix('<'){(body,true)}
            else if let Some(body)=tail.strip_prefix('"'){(body,false)}
            else{continue;};
        if let Some(stop)=body.find(['>','"']).filter(|stop|*stop!=0){found.push((body[..stop].to_owned(),system));}
    }
    Ok(found)
}

fn language(path:&str)->&'static str{
    if path.ends_with(".c"){"c"}else if path.to_ascii_lowercase().ends_with(".m"){"objc"}
    else if path.to_ascii_lowercase().ends_with(".mm"){"objc++"}else{"c++"}
}

fn ordered(fields:&[(&str,Value)])->String{
    let pairs=fields.iter().map(|(key,value)|format!("{}:{value}",json!(key))).collect::<Vec<_>>();
    format!("{{{}}}",pairs.join(","))
}

fn plan_document(target:&Value,compiler:&Value,dependency_includes:&BTreeSet<&str>,dependency_sources:&BTreeSet<&str>)->String{
    let sources=strings(&target["sources"]).map(|path|ordered(&[("path",json!(path)),("language",json!(language(path)))])).collect::<Vec<_>>();
    let sources=format!("[{}]",sources.join(","));
    let fields=[
        ("kind",target["type"].to_string()),("compiler",compiler["cxx"].to_string()),("cCompiler",compiler["c"].to_string()),
        ("sources",sources),("flags",target["flags"].to_string()),("defines",target["defines"].to_string()),
        ("includeDirectories",target["includeDirectories"].to_string()),("publicIncludeDirectories",target["publicIncludeDirectories"].to_string()),
        ("dependencyIncludeDirectories",json!(dependency_includes).to_string()),("dependencySources",json!(dependency_sources).to_string()),
    ];
    let pairs=fields.iter().map(|(key,raw)|format!("{}:{raw}",json!(key))).collect::<Vec<_>>();
    format!("{{{}}}",pairs.join(","))
}

pub(super) fn plan(
    files:Vec<String>,mut read:impl FnMut(&str)->Result<String,i32>,project:&Value,cancelled:&dyn Fn()->bool,
)->Result<(Value,Value,usize),i32>{
    let files=files.iter().map(String::as_str).collect::<HashSet<_>>();
    let targets=project["targets"].as_array().unwrap();
    let compiler=&project["compiler"];
    let mut by_name=HashMap::new();
    for (index,target) in targets.iter().enumerate(){
        if by_name.insert(target["name"].as_str().unwrap(),index).is_some(){return Err(unavailable());}
    }
    let mut headers=Vec::new();
    let mut owner=HashMap::new();
    for (index,target) in targets.iter().enumerate(){
        check(cancelled)?;
        let mut public=BTreeSet::new();
        for dir in strings(&target["publicIncludeDirectories"]){
            for file in &files{
                check(cancelled)?;
                if header(file)&&(dir=="."||dir.is_empty()||file.strip_prefix(dir).is_some_and(|tail|tail.starts_with('/'))){
                    public.insert(*file);
                    owner.entry(*file).or_insert(index);
                }
            }
        }
        headers.push(public);
    }
    let mut scan=HashMap::new();
    let mut private=Vec::new();
    for (index,target) in targets.iter().enumerate(){
        check(cancelled)?;
        let mut include_dirs=strings(&target["includeDirectories"]).collect::<BTreeSet<_>>();
        for dependency in strings(&target["dependencies"]).filter_map(|name|by_name.get(name)){
            include_dirs.extend(strings(&targets[*dependency]["publicIncludeDirectories"]));
        }
        let mut found=BTreeSet::new();
        let mut seen=HashSet::new();
        let mut queue=strings(&target["sources"]).collect::<Vec<_>>();
        while let Some(file)=queue.pop(){
            check(cancelled)?;
            if !files.contains(file){continue;}
            if let std::collections::hash_map::Entry::Vacant(slot)=scan.entry(file){
                slot.insert(includes(&read(file)?,cancelled)?);
            }
            for (name,system) in &scan[file]{
                check(cancelled)?;
                let candidate=(!system).then_some(directory(file)).into_iter().chain(include_dirs.iter().copied())
                    .find_map(|dir|files.get(normalize(dir,name,"").as_str()).copied());
                if let Some(hit)=candidate.filter(|hit|seen.insert(*hit)){
                    queue.push(hit);
                    if header(hit)&&!headers[index].contains(hit)&&owner.get(hit).is_none_or(|owner|*owner==index){found.insert(hit);}
                }
            }
        }
        private.push(found);
    }
    let mut units=Vec::new();
    let mut edges=Vec::new();
    let mut total=0;
    for (index,target) in targets.iter().enumerate(){
        check(cancelled)?;
        let name=target["name"].as_str().unwrap();
        let exec=target["type"]=="executable";
        let deps=strings(&target["dependencies"]).filter_map(|name|by_name.get(name).map(|&index|(format!("cpp:{name}"),index))).collect::<BTreeMap<_,_>>();
        edges.push(deps.values().copied().collect::<Vec<_>>());
        total+=deps.len();
        let dependencies=deps.keys().map(|unit|json!({"unit":unit,"use":if exec{"both"}else{"interface"}})).collect::<Vec<_>>();
        let mut transitive=HashSet::new();
        if exec{
            let mut queue=deps.values().copied().collect::<Vec<_>>();
            while let Some(dependency)=queue.pop(){
                check(cancelled)?;
                if dependency!=index&&transitive.insert(dependency){
                    queue.extend(strings(&targets[dependency]["dependencies"]).filter_map(|name|by_name.get(name).copied()));
                }
            }
        }
        let dependency_sources=transitive.iter().flat_map(|&dep|strings(&targets[dep]["sources"])).collect::<BTreeSet<_>>();
        let dependency_includes=transitive.iter().flat_map(|&dep|strings(&targets[dep]["includeDirectories"]).chain(strings(&targets[dep]["publicIncludeDirectories"]))).collect::<BTreeSet<_>>();
        let mut sources=strings(&target["sources"]).collect::<BTreeSet<_>>();
        sources.extend(if exec{&private[index]}else{&headers[index]});
        let mut inputs=if exec {
            dependency_sources.iter().copied().chain(transitive.iter().flat_map(|&dep|private[dep].iter().copied())).collect::<BTreeSet<_>>()
        }else{private[index].clone()};
        if files.contains("CMakeLists.txt"){inputs.insert("CMakeLists.txt");}
        inputs.retain(|file|!sources.contains(file));
        let embedded=plan_document(target,compiler,&dependency_includes,&dependency_sources);
        let mut env=json!({"SEMIO_CPP_PLAN":embedded});
        if exec{env["SEMIO_BAZEL_INPUTS"]=json!("sources");}
        let argv=[compiler["cxx"].as_str().unwrap(),"-c"].into_iter().chain(strings(&target["sources"])).collect::<Vec<_>>();
        units.push(json!({"id":format!("cpp:{name}"),"language":"cpp","kind":if exec{"binary"}else{"library"},"label":name,
            "sources":sources,"inputs":inputs,"dependencies":dependencies,"externals":[],"interface":if exec{Value::Null}else{json!({"kind":"cpp-public-headers"})},
            "outputs":[if exec{name.to_owned()}else{format!("lib{name}.a")}],"toolchain":{"id":compiler["version"],"parts":[]},
            "action":{"argv":argv,"env":env}}));
    }
    Ok((json!({"version":1,"units":units}),json!(edges),total))
}
