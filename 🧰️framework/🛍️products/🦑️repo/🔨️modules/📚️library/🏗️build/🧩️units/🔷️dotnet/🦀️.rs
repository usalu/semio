//! 🔷️ Plans indexed .NET projects, compile item ownership and reference-assembly edges.

use super::{directory,normalize,unavailable};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,HashMap,HashSet};

fn check(cancelled:&dyn Fn()->bool)->Result<(),i32>{
    if cancelled(){Err(130)}else{Ok(())}
}

struct Element<'a>{name:&'a str,attributes:&'a str,body:Option<&'a str>}

fn comments(text:&str,cancelled:&dyn Fn()->bool)->Result<String,i32>{
    let mut clean=String::new();
    let mut rest=text;
    while let Some((before,after))=rest.split_once("<!--"){
        check(cancelled)?;
        clean.push_str(before);
        rest=after.split_once("-->").ok_or_else(unavailable)?.1;
    }
    clean.push_str(rest);
    Ok(clean)
}

fn name_byte(byte:u8)->bool{byte.is_ascii_alphanumeric()||matches!(byte,b'_'|b'.'|b'-')}

fn tags<'a>(text:&'a str,wanted:Option<&[&str]>,cancelled:&dyn Fn()->bool)->Result<Vec<Element<'a>>,i32>{
    let lower=wanted.map(|_|text.to_ascii_lowercase());
    let mut at=0;
    let mut found=Vec::new();
    while let Some(open)=text[at..].find('<'){
        check(cancelled)?;
        let start=at+open+1;
        let length=text[start..].bytes().take_while(|byte|name_byte(*byte)).count();
        let name=&text[start..start+length];
        at=start+length;
        if name.is_empty() || wanted.is_some_and(|list|!list.iter().any(|want|name.eq_ignore_ascii_case(want))){continue;}
        let closing=text[at..].find('>').ok_or_else(unavailable)?+at;
        let tail=&text[at..closing];
        if tail.starts_with(':'){continue;}
        at=closing+1;
        if let Some(attributes)=tail.strip_suffix('/'){
            found.push(Element{name,attributes,body:None});
            continue;
        }
        let end=if let Some(lower)=&lower{
            lower[at..].find(&format!("</{}>",name.to_ascii_lowercase()))
        }else{text[at..].find(&format!("</{name}>"))}.ok_or_else(unavailable)?+at;
        found.push(Element{name,attributes:tail,body:Some(&text[at..end])});
        at=end+name.len()+3;
    }
    Ok(found)
}

/// 📎️ Detects authored MSBuild elements, including those in conditional groups.
pub fn contains_elements(text:&str,wanted:&[&str],cancelled:&dyn Fn()->bool)->Result<bool,i32>{
    Ok(!tags(&comments(text,cancelled)?,Some(wanted),cancelled)?.is_empty())
}

fn attribute<'a>(tag:&'a str,wanted:&str)->Option<&'a str>{
    let mut words=tag.trim_start();
    while !words.is_empty(){
        let length=words.bytes().take_while(|byte|name_byte(*byte)||*byte==b':').count();
        let name=&words[..length];
        let equals=words[length..].trim_start().strip_prefix('=')?.trim_start();
        let quote=equals.chars().next().filter(|ch|matches!(ch,'\''|'"'))?;
        let (value,after)=equals[1..].split_once(quote)?;
        if name.eq_ignore_ascii_case(wanted){return Some(value);}
        words=after.trim_start();
    }
    None
}

fn condition(attributes:&str)->bool{
    let lower=attributes.to_ascii_lowercase();
    lower.match_indices("condition").any(|(start,_)|{
        (start==0||!lower.as_bytes()[start-1].is_ascii_alphanumeric()&&lower.as_bytes()[start-1]!=b'_') &&
            lower[start+"condition".len()..].trim_start().starts_with('=')
    })
}

#[derive(Default)]
struct Facts<'a>{
    properties:HashMap<&'a str,&'a str>,
    references:Vec<&'a str>,
    packages:Vec<(&'a str,&'a str)>,
    includes:Vec<&'a str>,
    removes:Vec<&'a str>,
}

fn facts<'a>(text:&'a str,cancelled:&dyn Fn()->bool)->Result<Facts<'a>,i32>{
    let mut facts=Facts::default();
    for group in tags(text,Some(&["PropertyGroup","ItemGroup"]),cancelled)? {
        let Some(body)=group.body else{continue;};
        if condition(group.attributes){continue;}
        if group.name.eq_ignore_ascii_case("PropertyGroup"){
            for property in tags(body,None,cancelled)?{
                if property.name.contains('-') || !property.name.as_bytes().first().is_some_and(|byte|byte.is_ascii_alphabetic()||*byte==b'_'){continue;}
                if let Some(value)=property.body {facts.properties.insert(property.name,value.trim());}
            }
        }else{
            for item in tags(body,Some(&["ProjectReference","PackageReference","Compile"]),cancelled)?{
                let include=attribute(item.attributes,"Include").filter(|value|!value.is_empty());
                if item.name.eq_ignore_ascii_case("ProjectReference"){
                    facts.references.extend(include);
                }else if item.name.eq_ignore_ascii_case("PackageReference"){
                    if let Some(id)=include{
                        let version=if let Some(value)=attribute(item.attributes,"Version"){value}else{
                            let child=tags(item.body.unwrap_or_default(),Some(&["Version"]),cancelled)?;
                            child.first().and_then(|value|value.body).map(str::trim).unwrap_or_default()
                        };
                        facts.packages.push((id,version));
                    }
                }else{
                    facts.includes.extend(include);
                    facts.removes.extend(attribute(item.attributes,"Remove").filter(|value|!value.is_empty()));
                }
            }
        }
    }
    Ok(facts)
}

fn segment(pattern:&str,value:&str)->bool{
    let pattern=pattern.chars().collect::<Vec<_>>();
    let value=value.chars().collect::<Vec<_>>();
    let (mut left,mut right,mut start,mut star)=(0,0,0,None);
    while right<value.len(){
        if pattern.get(left)==Some(&'*'){star=Some(left);start=right;left+=1;}
        else if pattern.get(left).is_some_and(|ch|*ch=='?'||*ch==value[right]){left+=1;right+=1;}
        else if let Some(at)=star{start+=1;right=start;left=at+1;}
        else{return false;}
    }
    pattern[left..].iter().all(|ch|*ch=='*')
}

fn glob(pattern:&str,value:&str)->bool{
    let value=value.split('/').collect::<Vec<_>>();
    let mut possible=vec![false;value.len()+1];
    possible[0]=true;
    let mut parts=pattern.split('/').peekable();
    while let Some(part)=parts.next(){
        if part=="**"{
            if parts.peek().is_none(){return possible[..value.len()].iter().any(|entry|*entry);}
            for index in 1..possible.len(){possible[index]|=possible[index-1];}
        }else{
            for index in (1..possible.len()).rev(){possible[index]=possible[index-1]&&segment(part,value[index-1]);}
            possible[0]=false;
        }
    }
    possible[value.len()]
}

struct Project{
    path:String,
    assembly:String,
    frameworks:String,
    nullable:String,
    language:String,
    references:Vec<String>,
    packages:Vec<String>,
    compile:BTreeSet<String>,
    library:bool,
    test:bool,
}

fn id(path:&str)->String{format!("dotnet:{}",path.strip_suffix(".csproj").unwrap())}

fn compile_path(parent:&str,item:&str)->Option<String>{
    if item.starts_with(['/','\\'])||item.contains([':', '\0'])||["$(","@(","%("].iter().any(|marker|item.contains(marker)){return None;}
    let mut parts=parent.split('/').filter(|part|!part.is_empty()).collect::<Vec<_>>();
    for part in item.split(['/','\\']){
        match part{
            ""|"."=>{},
            ".."=>{parts.pop()?;},
            part=>parts.push(part),
        }
    }
    (!parts.is_empty()).then(||parts.join("/"))
}

pub(super) fn plan(
    mut files:Vec<String>,mut read:impl FnMut(&str)->Result<String,i32>,toolchain:&str,cancelled:&dyn Fn()->bool,
)->Result<(Value,Value,usize),i32>{
    files.sort_unstable();
    let set=files.iter().map(String::as_str).collect::<HashSet<_>>();
    let mut projects=Vec::new();
    let paths=files.iter().filter(|file|file.ends_with(".csproj")).collect::<Vec<_>>();
    let directories=paths.iter().map(|path|directory(path)).collect::<HashSet<_>>();
    for path in &paths{
        check(cancelled)?;
        let text=comments(&read(path)?,cancelled)?;
        let data=facts(&text,cancelled)?;
        let parent=directory(path);
        let property=|name:&str|data.properties.get(name).copied();
        let assembly=property("AssemblyName").unwrap_or_else(||path.rsplit('/').next().unwrap().strip_suffix(".csproj").unwrap());
        let is_test=property("IsTestProject").is_some_and(|value|value.eq_ignore_ascii_case("true")) ||
            data.packages.iter().any(|(name,_)|name.eq_ignore_ascii_case("microsoft.net.test.sdk"));
        let library=!is_test && property("OutputType").unwrap_or("Library").eq_ignore_ascii_case("library");
        let mut compile=BTreeSet::new();
        if !property("EnableDefaultCompileItems").is_some_and(|value|value.eq_ignore_ascii_case("false")){
            for file in files.iter().filter(|file|file.ends_with(".cs")){
                check(cancelled)?;
                let rest=if parent.is_empty(){file.as_str()}
                    else{let Some(rest)=file.strip_prefix(parent).and_then(|rest|rest.strip_prefix('/')) else{continue;};rest};
                if directory(rest).split('/').any(|part|matches!(part,"bin"|"obj")){continue;}
                if directories.iter().any(|other|other.len()>parent.len()&&file.strip_prefix(other).is_some_and(|tail|tail.starts_with('/'))){continue;}
                compile.insert(file.clone());
            }
        }
        for item in data.includes.into_iter().flat_map(|items|items.split(';').map(str::trim)){
            let Some(needle)=compile_path(parent,item)else{continue;};
            if item.contains(['*','?']){
                for file in &files{
                    check(cancelled)?;
                    if glob(&needle,file){compile.insert(file.clone());}
                }
            }else if needle.ends_with(".cs")||set.contains(needle.as_str()){compile.insert(needle);}
        }
        for item in data.removes{
            check(cancelled)?;
            let needle=normalize(parent,item,"");
            compile.retain(|file|!glob(&needle,file));
        }
        let frameworks=property("TargetFrameworks").or_else(||property("TargetFramework")).unwrap_or_default()
            .split(';').map(str::trim).filter(|value|!value.is_empty()).collect::<Vec<_>>().join(";");
        projects.push(Project{path:(*path).clone(),assembly:assembly.to_owned(),frameworks,
            nullable:property("Nullable").unwrap_or_default().into(),language:property("LangVersion").unwrap_or_default().into(),
            references:data.references.into_iter().map(|path|normalize(parent,path,"")).collect(),
            packages:data.packages.into_iter().map(|(name,version)|format!("nuget:{name}@{version}")).collect(),
            compile,library,test:is_test});
    }
    let indices=projects.iter().enumerate().map(|(index,project)|(project.path.as_str(),index)).collect::<HashMap<_,_>>();
    let mut units=Vec::new();
    let mut edges=Vec::new();
    let mut total=0;
    for project in &projects{
        check(cancelled)?;
        let mut dependencies=BTreeMap::new();
        for path in &project.references{
            if let Some(&index)=indices.get(path.as_str()).filter(|&&index|projects[index].library){dependencies.insert(id(path),index);}
        }
        edges.push(dependencies.values().copied().collect::<Vec<_>>());
        total+=dependencies.len();
        let dependencies=dependencies.keys().map(|unit|json!({"unit":unit,"use":if project.library{"interface"}else{"implementation"}})).collect::<Vec<_>>();
        let mut externals=project.packages.clone();
        externals.sort_unstable();
        let parent=directory(&project.path);
        let mut ancestors=parent;
        let mut inputs=BTreeSet::from([project.path.clone()]);
        let lock=normalize(parent,"packages.lock.json","");
        if set.contains(lock.as_str()){inputs.insert(lock);}
        loop{
            for name in ["Directory.Build.props","Directory.Build.targets","Directory.Packages.props","global.json","nuget.config","NuGet.Config"]{
                let path=normalize(ancestors,name,"");
                if set.contains(path.as_str()){inputs.insert(path);}
            }
            if ancestors.is_empty(){break;}
            ancestors=directory(ancestors);
        }
        inputs.retain(|path|!project.compile.contains(path));
        let parts=[format!("frameworks={}",project.frameworks),"configuration=Release".to_owned(),
            format!("nullable={}",project.nullable),format!("lang={}",project.language)];
        let kind=if project.test{"test"}else if project.library{"library"}else{"binary"};
        let interface=if project.library{json!({"kind":"dotnet-reference-assembly"})}else{Value::Null};
        units.push(json!({"id":id(&project.path),"language":"dotnet","kind":kind,"label":project.assembly,
            "sources":project.compile,"inputs":inputs,"dependencies":dependencies,"externals":externals,"interface":interface,
            "outputs":[format!("{}.dll",project.assembly)],"toolchain":{"id":toolchain,"parts":parts},
            "action":{"argv":["dotnet",if project.test{"test"}else{"build"},&project.path,"-c","Release","--nologo","-p:ProduceReferenceAssembly=true","-p:Deterministic=true","-p:DeterministicSourcePaths=false","-p:DebugType=none","-p:UseSharedCompilation=false","-p:BaseIntermediateOutputPath={out}/obj/","-p:OutDir={out}/bin/"],
                "env":{"DOTNET_CLI_TELEMETRY_OPTOUT":"1","DOTNET_NOLOGO":"1","MSBUILDDISABLENODEREUSE":"1","SEMIO_DOTNET_ASSEMBLY":project.assembly,"SEMIO_BAZEL_INPUTS":"sources"}}}));
    }
    Ok((json!({"version":1,"units":units}),json!(edges),total))
}
