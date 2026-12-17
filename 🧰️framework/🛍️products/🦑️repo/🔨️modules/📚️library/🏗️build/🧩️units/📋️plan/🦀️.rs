//! 🧩️ Builds and validates neutral compilation unit plans from admitted language inputs.

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
pub use serde_json::Value;
use serde_json::json;
use std::collections::{HashMap,HashSet};
use std::sync::LazyLock;

#[path = "📥️admitted/🦀️.rs"]
pub mod admitted;
pub use semio_framework_repo_library_build_unit_inventory as source_inventory;

#[path = "../🕸️graph/🦀️.rs"]
mod graph;
pub use graph::layers;
#[path = "../🕸️wit/🦀️.rs"]
mod wit;
#[path = "../📓️tex/🦀️.rs"]
mod tex;
#[path = "../📓️tex/🏃️execution/📜️policy/🦀️.rs"]
pub mod tex_policy;
#[path = "../🔷️dotnet/🦀️.rs"]
mod dotnet;
pub use dotnet::contains_elements as dotnet_contains_elements;
#[path = "../🛠️cpp/🦀️.rs"]
mod cpp;
#[path = "../🐍️python/🦀️.rs"]
mod python;
pub use python::{header_body as python_header_body,parse_import as parse_python_import,tokens as python_tokens,Import as PythonImport};
#[path = "../🐹️go/🦀️.rs"]
mod go;
pub use go::overlay::{inventory as go_overlay_inventory, suite as go_suite_plan, Limits as GoOverlayLimits, Suite as GoSuitePlan};
use semio_framework_repo_library_build_unit_emission as emit;
pub use emit::{unit_target_name,BAZEL_RULE,NxEmission};
#[path = "../../🟦️typescript/🧩️units/🦀️.rs"]
pub mod typescript;

/// 🧮️ Runs the owned WIT language action on admitted source bytes.
pub fn execute_wit(files:&[String],dependencies:&[Value],limits:&Value,cancelled:&dyn Fn()->bool) -> Result<(String,String,String),i32> {
    wit::canonical::execute(files,dependencies,limits,cancelled)
}

pub const UNIT_SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");
static NX_LAYOUT:LazyLock<Value>=LazyLock::new(||{
    serde_json::from_str::<Value>(UNIT_SCHEMA).expect("unit schema")["definitions"]["NxEmission"]["const"].clone()
});

pub static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔣️.json")).expect("unit policy"));
static GRAPH: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let source: Value = serde_json::from_str(UNIT_SCHEMA).expect("unit schema");
    let schema = json!({"$ref":"#/definitions/Graph","definitions":source["definitions"]});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("unit graph schema")
});
const CANCELLED: i32 = 130;

fn unavailable() -> i32 { 75 }

fn normalize(directory: &str,name: &str, extension: &str) -> String {
    let path=if directory.is_empty() { format!("{name}{extension}") } else { format!("{directory}/{name}{extension}") };
    let mut parts=Vec::new();
    for part in path.split(['/','\\']) {
        match part {
            ""|"." => (),
            ".." => { parts.pop(); },
            value => parts.push(value),
        }
    }
    parts.join("/")
}

fn directory(path: &str) -> &str { path.rsplit_once('/').map_or("",|(directory,_)|directory) }

/// 📊️ The completed graph and the counts used by the public plan.
pub struct Plan {
    pub graph: Value,
    pub units: usize,
    pub edges: usize,
    pub layers: usize,
    depths: Vec<usize>,
}

impl Plan {
    /// 📥️ Validates the bounded output of the admitted public planner and restores dependency layers.
    pub fn from_document(document:&str,maximum:usize,cancelled:&dyn Fn()->bool)->Result<Self,i32>{
        if cancelled(){return Err(CANCELLED);}
        if document.len()>maximum||GRAPH.validate_json(document).is_err(){return Err(unavailable());}
        let graph:Value=serde_json::from_str(document).map_err(|_|unavailable())?;
        let rows=graph["units"].as_array().unwrap();
        let mut positions=HashMap::with_capacity(rows.len());
        for (index,row) in rows.iter().enumerate(){
            if cancelled(){return Err(CANCELLED);}
            if positions.insert(row["id"].as_str().unwrap(),index).is_some(){return Err(unavailable());}
        }
        let mut edges=0;
        let mut dependencies=Vec::with_capacity(rows.len());
        for (index,row) in rows.iter().enumerate(){
            let mut seen=HashSet::new();
            let mut deps=Vec::new();
            for entry in row["dependencies"].as_array().unwrap(){
                if cancelled(){return Err(CANCELLED);}
                let target=*positions.get(entry["unit"].as_str().unwrap()).ok_or_else(unavailable)?;
                let needs_interface=matches!(entry["use"].as_str().unwrap(),"interface"|"both");
                if target==index||!seen.insert(target)||needs_interface&&rows[target]["interface"].is_null(){return Err(unavailable());}
                deps.push(target);edges+=1;
            }
            dependencies.push(deps);
        }
        finish(graph,json!(dependencies),edges,cancelled)
    }

    /// 📂️ Returns the canonical spec filename for an admitted delivery id.
    pub fn emission_spec(id:&str) -> Option<String> { unit_target_name(id).map(|name|format!("{name}.json")) }

    /// 📑️ Lists units in dependency depth and code-point order for publication.
    pub fn ordered_units(&self) -> impl Iterator<Item=&Value> {
        self.ordered_units_with_layers().map(|(_,unit)|unit)
    }

    /// 🪜️ Supplies the existing topological layer with each ordered unit.
    pub fn ordered_units_with_layers(&self) -> impl Iterator<Item=(usize,&Value)> {
        let rows=self.graph["units"].as_array().unwrap();
        self.ordered_indices().map(|index|(self.depths[index],&rows[index]))
    }

    fn ordered_indices(&self)->impl Iterator<Item=usize> {
        let rows=self.graph["units"].as_array().unwrap();
        let mut order:Vec<_>=(0..rows.len()).collect();
        order.sort_unstable_by_key(|&index|(self.depths[index],rows[index]["id"].as_str().unwrap()));
        order.into_iter()
    }

    /// 🎯 Renders the ordinary Nx targets document from the admitted graph.
    pub fn nx(&self,maximum:usize,cancelled:&dyn Fn()->bool)->Result<NxEmission,i32>{
        emit::nx(self.graph["units"].as_array().unwrap(),self.ordered_indices(),&NX_LAYOUT,maximum,cancelled)
    }

    /// 📦️ Renders the Bazel build file using the admitted graph and its original inputs.
    pub fn bazel(&self, inventory:&[Value], language:&str, max_bytes:usize, max_visits:usize,
        cancelled:&dyn Fn()->bool) -> Result<Option<String>,i32> {
        match emit::bazel(self.graph["units"].as_array().unwrap(),self.ordered_indices(),inventory,language,
            &POLICY,max_bytes,max_visits,cancelled) {
            Ok(text)=>Ok(Some(text)),
            Err(code) if code==unavailable()=>Ok(None),
            Err(code)=>Err(code),
        }
    }
}

/// 🗂️ The observed language inputs owned by the caller.
pub enum Source<'a> {
    Wit,
    Tex(&'a str),
    Dotnet(&'a str),
    Cpp(&'a Value),
    Python(&'a str),
    Go(&'a Value),
}

impl Source<'_> {
    /// 🏷️ The authored selector for this planner's inputs.
    pub fn language(&self) -> &'static str {
        match self {
            Self::Wit=>"wit",Self::Tex(_)=>"tex",Self::Dotnet(_)=>"dotnet",Self::Cpp(_)=>"cpp",Self::Python(_)=>"python",Self::Go(_)=>"go",
        }
    }
}

/// 🧮️ Projects one admitted inventory, retaining caller cancellation and read errors.
pub fn plan(paths: Vec<String>, source: Source<'_>, read: impl FnMut(&str)->Result<String,i32>,
    maximum_document: usize, depth: usize, cancelled: &dyn Fn()->bool) -> Result<Plan,i32> {
    let (graph, dependencies, edges) = match source {
        Source::Wit=>wit::plan(paths,read,depth,cancelled)?,
        Source::Tex(toolchain)=>tex::plan(paths,read,toolchain,cancelled)?,
        Source::Dotnet(toolchain)=>dotnet::plan(paths,read,toolchain,cancelled)?,
        Source::Cpp(project)=>cpp::plan(paths,read,project,cancelled)?,
        Source::Python(toolchain)=>python::plan(paths,read,toolchain,cancelled)?,
        Source::Go(context)=>go::plan(paths,read,context,cancelled)?,
    };
    let bytes=serde_json::to_string(&graph).map_err(|_|2)?;
    if bytes.len()>maximum_document || GRAPH.validate_json(&bytes).is_err(){return Err(unavailable());}
    finish(graph,dependencies,edges,cancelled)
}

fn finish(graph:Value,dependencies:Value,edges:usize,cancelled:&dyn Fn()->bool)->Result<Plan,i32>{
    let mut owned=HashSet::new();
    for unit in graph["units"].as_array().unwrap() {
        for source in unit["sources"].as_array().unwrap().iter().filter_map(Value::as_str) {
            if cancelled(){return Err(CANCELLED);}
            if !owned.insert(source){return Err(unavailable());}
        }
    }
    let depths=layers(&dependencies,cancelled).map_err(|status|if status==2 {unavailable()} else {status})?;
    let units=depths.len();
    let layers=depths.iter().max().map_or(0,|height|height+1);
    Ok(Plan{graph,units,edges,layers,depths})
}

#[cfg(test)]
mod emission_tests {
    use super::*;

    #[test]
    fn nx_emission_matches_neutral_bytes_and_stops_before_publication() {
        let cases:Value=serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
        for case in cases["nxEmission"].as_array().unwrap(){
            let mut graph=cases["graphs"].as_array().unwrap().iter().find(|row|row["name"]==case["graph"]).unwrap()["graph"].clone();
            if case["consumeBoth"]==true {
                let unit=graph["units"].as_array_mut().unwrap().iter_mut().find(|unit|unit["id"]=="go:c").unwrap();
                unit["dependencies"][0]["use"]="both".into();
            }
            let plan=Plan::from_document(&graph.to_string(),65536,&||false).unwrap();
            let maximum=case["bytes"].as_u64().unwrap_or(65536) as usize;
            if case["sha256"].is_null() {
                assert!(matches!(plan.nx(maximum,&||false),Err(code) if code==unavailable()));
                continue;
            }
            let result=plan.nx(maximum,&||false).unwrap();
            assert_eq!(result.bytes.len(),maximum);
            assert_eq!(semio_framework_hash::sha256_hex(&result.bytes),case["sha256"].as_str().unwrap());
            assert!(matches!(plan.nx(maximum-1,&||false),Err(code) if code==unavailable()));
            let checkpoints=std::cell::Cell::new(0);
            let stop=||{checkpoints.set(checkpoints.get()+1);checkpoints.get()>plan.units+3};
            assert!(matches!(plan.nx(maximum,&stop),Err(CANCELLED)));
        }
        let empty=Plan::from_document(r#"{"version":1,"units":[]}"#,100,&||false).unwrap();
        assert_eq!(empty.nx(3,&||false).unwrap().bytes,b"[]\n");
    }
}
