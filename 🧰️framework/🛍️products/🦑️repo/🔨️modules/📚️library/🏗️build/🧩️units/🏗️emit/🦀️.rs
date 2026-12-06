//! 🏗️ Renders delivery artifacts from a validated unit graph within the worker's output budget.

pub use serde_json::Value;
use serde::ser::{SerializeSeq, Serializer};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::{self,Write};


pub const BAZEL_RULE: &str = include_str!("⚖️rule/🔣️.json");
const CANCELLED: i32 = 130;

fn unavailable()->i32 { 75 }

fn directory(path:&str)->&str{path.rsplit_once('/').map_or("",|(directory,_)|directory)}


struct Row<'a> {
    unit: &'a Value,
    name: String,
    sources: BTreeSet<&'a str>,
    edges: Vec<(usize,&'a str)>,
}

fn target_name(id: &str) -> String {
    let slug=id.split(|character:char|!character.is_ascii_alphanumeric()).filter(|part|!part.is_empty())
        .collect::<Vec<_>>().join("-").to_ascii_lowercase();
    let slug=if slug.is_empty() {"x"} else {&slug[..slug.len().min(48)]};
    format!("unit-{slug}-{}",&semio_framework_hash::sha256_hex(id.as_bytes())[..8])
}

/// 🏷️ Uses the same WIT action target identity in Bazel and Nx outputs.
pub fn unit_target_name(id:&str) -> Option<String> {
    id.chars().all(|character|character.is_ascii()||
        matches!(character,'\u{1f300}'..='\u{1faff}'|'\u{fe0e}'|'\u{fe0f}'|'\u{200d}'))
        .then(||target_name(id))
}

struct Output { text:String, limit:usize }

impl Output {
    fn write(&mut self, text:&str) -> Result<(),i32> {
        if self.text.len().saturating_add(text.len())>self.limit { return Err(unavailable()); }
        self.text.push_str(text);
        Ok(())
    }

    fn quoted(&mut self,value:&str) -> Result<(),i32> { self.write(&serde_json::to_string(value).map_err(|_|2)?) }

    fn attribute(&mut self,name:&str,value:&str) -> Result<(),i32> {
        self.write(&format!("    {name} = "))?;
        self.quoted(value)?;
        self.write(",\n")
    }

    fn list<'a>(&mut self,name:&str,items:impl IntoIterator<Item=&'a str>) -> Result<(),i32> {
        self.write(&format!("    {name} = ["))?;
        for (index,value) in items.into_iter().enumerate() {
            if index>0 { self.write(", ")?; }
            self.quoted(value)?;
        }
        self.write("],\n")
    }
}

fn own_sources<'a>(unit:&'a Value, inventory:&HashSet<&'a str>) -> BTreeSet<&'a str> {
    let mut sources:BTreeSet<_>=unit["sources"].as_array().unwrap().iter().chain(unit["inputs"].as_array().unwrap())
        .map(|value|value.as_str().unwrap()).collect();
    if unit["language"]=="go" {
        let first=unit["sources"].get(0).and_then(Value::as_str).unwrap_or("");
        let mut path=directory(first);
        loop {
            let prefix=if path.is_empty() {String::new()} else {format!("{path}/")};
            if let Some(&module)=inventory.get(format!("{prefix}go.mod").as_str()) {
                sources.insert(module);
                if let Some(&sum)=inventory.get(format!("{prefix}go.sum").as_str()) { sources.insert(sum); }
                break;
            }
            if path.is_empty() { break; }
            path=directory(path);
        }
    }
    sources
}

/// 🧱 Renders a bounded Bazel document in the caller's validated graph order.
pub fn bazel(units:&[Value],order:impl Iterator<Item=usize>,files:&[Value],language:&str,policy:&Value,
    max_bytes:usize,max_visits:usize,cancelled:&dyn Fn()->bool)->Result<String,i32>{
    let mut indices=HashMap::with_capacity(units.len());
    for (index,unit) in units.iter().enumerate() {
        if cancelled() { return Err(CANCELLED); }
        let id=unit["id"].as_str().unwrap();
        if !id.is_ascii() || indices.insert(id,index).is_some() { return Err(unavailable()); }
    }
    let inventory:HashSet<_>=files.iter().filter_map(Value::as_str).filter(|path|matches!(path.rsplit('/').next(),Some("go.mod"|"go.sum"))).collect();
    let mut rows=Vec::with_capacity(units.len());
    for unit in units {
        if cancelled() { return Err(CANCELLED); }
        let edges=unit["dependencies"].as_array().unwrap().iter().map(|edge|{
            let id=edge["unit"].as_str().unwrap();
            let target=*indices.get(id).ok_or_else(unavailable)?;
            Ok((target,edge["use"].as_str().unwrap()))
        }).collect::<Result<_,i32>>()?;
        rows.push(Row{unit,name:target_name(unit["id"].as_str().unwrap()),sources:own_sources(unit,&inventory),edges});
    }
    let mut output=Output{text:String::new(),limit:max_bytes};
    let mut visited=vec![usize::MAX;units.len()];
    let mut stack=Vec::new();
    let mut remaining=max_visits;
    output.write("load(\"//:units.bzl\", \"repo_unit\")\n")?;
    for index in order {
        if cancelled() { return Err(CANCELLED); }
        let row=&rows[index];
        let mode=&row.unit["action"]["env"]["SEMIO_BAZEL_INPUTS"];
        let reads_sources=mode=="sources" || (mode.is_null() && row.edges.iter().any(|&(target,kind)| {
            kind!="declared" && rows[target].unit["interface"]["kind"].as_str().is_some_and(|kind|policy["interfaceKinds"][kind]["bazel"]=="sources")
        }));
        output.write("\nrepo_unit(\n")?;
        output.attribute("name",&row.name)?;
        output.attribute("unit",row.unit["id"].as_str().unwrap())?;
        output.attribute("spec",&format!("specs/{}.json",row.name))?;
        output.list("srcs",row.sources.iter().copied())?;
        if reads_sources {
            let mut dependency_sources=BTreeSet::new();
            stack.push(index);
            while let Some(dependency)=stack.pop() {
                if cancelled() { return Err(CANCELLED); }
                remaining=remaining.checked_sub(1).ok_or_else(unavailable)?;
                if visited[dependency]==index { continue; }
                visited[dependency]=index;
                let related=&rows[dependency];
                remaining=remaining.checked_sub(related.sources.len()).ok_or_else(unavailable)?;
                dependency_sources.extend(related.sources.difference(&row.sources).copied());
                stack.extend(related.edges.iter().map(|edge|edge.0));
            }
            if !dependency_sources.is_empty() { output.list("dep_srcs",dependency_sources)?; }
        }
        let mut interface=Vec::new();
        let mut implementation=Vec::new();
        for &(target,kind) in &row.edges {
            if matches!(kind,"interface"|"both") { interface.push(format!(":{}",rows[target].name)); }
            if matches!(kind,"implementation"|"both") { implementation.push(format!(":{}",rows[target].name)); }
        }
        for (attribute,mut deps) in [("iface_deps",interface),("impl_deps",implementation)] {
            if deps.is_empty() { continue; }
            deps.sort_unstable();
            output.list(attribute,deps.iter().map(String::as_str))?;
        }
        if !row.unit["interface"].is_null() { output.write("    has_interface = True,\n")?; }
        output.attribute("toolchain",row.unit["toolchain"]["id"].as_str().unwrap())?;
        output.write("    env = {\"SEMIO_LANGUAGE\": ")?;
        output.quoted(language)?;
        output.write("},\n")?;
        output.attribute("runner","//:runner")?;
        output.write(")\n")?;
    }
    Ok(output.text)
}


/// 📦 Nx output and workspace-relative artifact names derived from the unit contract.
pub struct NxEmission {
    pub document:&'static str,
    pub spec_root:&'static str,
    pub bytes:Vec<u8>,
}

struct BoundedDocument { bytes:Vec<u8>, limit:usize }

impl Write for BoundedDocument {
    fn write(&mut self,bytes:&[u8])->io::Result<usize>{
        if bytes.len()>self.limit.saturating_sub(self.bytes.len()){
            return Err(io::Error::from(io::ErrorKind::FileTooLarge));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self)->io::Result<()> { Ok(()) }
}

#[derive(Serialize)]
#[serde(untagged)]
enum NxInput {
    Path(String),
    Output {
        #[serde(rename="dependentTasksOutputFiles")]
        pattern:String,
        transitive:bool,
    },
}

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct NxTarget<'a> {
    name:&'a str,
    unit:&'a str,
    executor:&'a str,
    command:Vec<&'a str>,
    cache:bool,
    inputs:Vec<NxInput>,
    outputs:Vec<String>,
    depends_on:Vec<&'a str>,
}

/// 🎯 Renders a bounded Nx document in the caller's validated graph order.
pub fn nx(units:&[Value],order:impl Iterator<Item=usize>,layout:&'static Value,limit:usize,
    cancelled:&dyn Fn()->bool)->Result<NxEmission,i32>{
    if cancelled(){return Err(CANCELLED);}
    let setting=|key:&str|layout[key].as_str().expect("Nx layout value");
    let spec_root=setting("specRoot");
    let output_root=setting("outputRoot");
    let interface=setting("interface");
    let implementation=setting("implementation");
    let launcher:Vec<_>=layout["launcher"].as_array().expect("Nx launcher").iter()
        .map(|part|part.as_str().expect("Nx launcher argument")).collect();
    let mut names=HashMap::with_capacity(units.len());
    for unit in units{
        if cancelled(){return Err(CANCELLED);}
        let id=unit["id"].as_str().unwrap();
        names.insert(id,unit_target_name(id).ok_or_else(unavailable)?);
    }
    let mut document=BoundedDocument{bytes:Vec::new(),limit};
    let mut serializer=serde_json::Serializer::pretty(&mut document);
    let mut targets=serializer.serialize_seq(Some(units.len())).map_err(|_|unavailable())?;
    for index in order{
        let unit=&units[index];
        if cancelled(){return Err(CANCELLED);}
        let id=unit["id"].as_str().unwrap();
        let name=names[id].as_str();
        let spec=format!("{spec_root}/{name}.json");
        let mut command=launcher.clone();
        command.extend(["exec","--spec",&spec,"--out-root",output_root]);
        let mut inputs=Vec::new();
        for path in ["sources","inputs"].into_iter().flat_map(|key|unit[key].as_array().unwrap()){
            if cancelled(){return Err(CANCELLED);}
            inputs.push(NxInput::Path(format!("{{workspaceRoot}}/{}",path.as_str().unwrap())));
        }
        inputs.push(NxInput::Path(format!("{{workspaceRoot}}/{spec}")));
        let mut depends_on=Vec::new();
        let (mut uses_interface,mut uses_implementation)=(false,false);
        for edge in unit["dependencies"].as_array().unwrap(){
            if cancelled(){return Err(CANCELLED);}
            let consumption=edge["use"].as_str().unwrap();
            uses_interface|=matches!(consumption,"interface"|"both");
            uses_implementation|=matches!(consumption,"implementation"|"both");
            depends_on.push(names[edge["unit"].as_str().unwrap()].as_str());
        }
        for (consumed,artifact) in [(uses_interface,interface),(uses_implementation,implementation)]{
            if consumed{inputs.push(NxInput::Output{pattern:format!("**/{artifact}"),transitive:false});}
        }
        depends_on.sort_unstable();
        let output=|artifact|format!("{{workspaceRoot}}/{output_root}/{name}/{artifact}");
        let mut outputs=vec![output(implementation)];
        if !unit["interface"].is_null(){outputs.push(output(interface));}
        targets.serialize_element(&NxTarget{
            name,unit:id,executor:setting("executor"),command,cache:true,inputs,outputs,depends_on,
        }).map_err(|_|unavailable())?;
    }
    targets.end().map_err(|_|unavailable())?;
    document.write_all(b"\n").map_err(|_|unavailable())?;
    if cancelled(){return Err(CANCELLED);}
    Ok(NxEmission{document:setting("document"),spec_root,bytes:document.bytes})
}
