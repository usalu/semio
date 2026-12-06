//! 🧩️ Verifies the readable assembly published with a complete current generation.

use super::{fragment, public_catalogue, read_head, reserved_visit, HeadError, JsonValue, POLICY, SCHEMA};
#[path="project_scope.rs"]
mod project_scope;
use public_catalogue::{Catalogue, GraphStoreBackend, ReportConsumer};
use semio_framework_hash::{hex_lower, Sha256};
use std::path::Path;
use std::time::Instant;

/// 🧭️ The output selected by an ordinary whole current graph request.
pub struct Request<'a> { pub file:Option<&'a str>, pub project:Option<&'a str> }

/// 🧾️ Describes the effect that follows a verified current assembly read.
#[derive(Clone, Copy)]
pub enum OutputScope<'a> { WholeStdout, WholeReport, Project { name:&'a str, report:bool } }

impl<'a> OutputScope<'a> {
    fn accepts(self, stale:bool, held_publication:bool) -> bool {
        !stale || held_publication || matches!(self,Self::WholeStdout | Self::Project {report:false,..})
    }

    fn project(self) -> Option<&'a str> {
        match self { Self::Project {name,..}=>Some(name), _=>None }
    }
}

/// 📥️ Accepts only an ordinary whole current graph within the existing direct selection.
pub fn requested<'a>(args:&'a [String], environment:&dyn Fn(&str)->Option<String>, default_backend:&str) -> Option<Request<'a>> {
    let rules = &super::worker::wire()["definitions"]["Ingress"]["const"];
    let (words,_,file,explicit) = public_catalogue::current_arguments(args, environment, default_backend, cfg!(unix), None)?;
    let project=match words.as_slice(){
        [word] if rules["graphOperation"].as_str()==Some(*word) => None,
        [word,subject,name] if explicit && rules["operation"].as_str()==Some(*word) && rules["projectSubject"].as_str()==Some(*subject) && !name.is_empty() => Some(*name),
        _=>return None,
    };
    Some(Request {file,project})
}

#[cfg(unix)]
pub use semio_framework_repo_cache_store::{publish_existing_report,publish_existing_report_guarded,report_wait_notice,ReportFailure};

/// 🔏️ Projects the ordinary local generation only while its published assembly and Original Store agree.
pub fn read(workspace:&Path, budget:&Path, backend:GraphStoreBackend, output:OutputScope<'_>, deadline:Instant, cancelled:&dyn Fn()->bool,
    progress:&dyn Fn(&str), report:Option<ReportConsumer<'_>>, render:impl FnOnce(&[u8], &JsonValue, &str, usize, &dyn Fn()->bool) -> Result<String,HeadError>) -> Result<Catalogue,HeadError> {
    public_catalogue::admitted(workspace, budget, backend, deadline, cancelled, progress, |files, registry, implementation, cancelled, source_holds| {
        let mut visit = reserved_visit(files);
        let head = read_head(registry.identity(), implementation, cancelled, &mut visit)?;
        if !output.accepts(head.stale,report.is_some()) { return Err(HeadError::Unsupported); }
        let project=output.project();
        let receipt = head.document.get("assembly").ok_or(HeadError::Unsupported)?;
        if receipt["registrySource"] != registry.source_digest() { return Err(HeadError::Changed); }
        if let Some(inventories)=receipt.get("inventories") {
            verify_inventories(files,inventories,cancelled)?;
        }
        let bytes = receipt["bytes"].as_u64().ok_or(HeadError::Corrupt)?;
        let limit = SCHEMA["definitions"]["Policy"]["const"]["maximumAssemblyBytes"].as_u64().ok_or(HeadError::Corrupt)?;
        if bytes == 0 || bytes > limit { return Err(HeadError::Unsupported); }
        let suffix = SCHEMA["definitions"]["Policy"]["const"]["assemblySuffix"].as_str().ok_or(HeadError::Corrupt)?;
        let digest = receipt["sha256"].as_str().ok_or(HeadError::Corrupt)?;
        let registry = receipt["registry"].as_str().ok_or(HeadError::Corrupt)?;
        let unavailable = head.document.get("catalogueUnavailable").ok_or(HeadError::Unsupported)?;
        let scope=project.map(|name|project_scope::select(&head.document,name,bytes as usize,cancelled)).transpose()?;
        let span=scope.as_ref().map_or(0..bytes as usize,|scope|scope.span.clone());
        let mut body=Vec::with_capacity(span.len());
        let mut observed=0usize;
        let mut hash=Sha256::new();
        let path=format!("{}/{digest}{suffix}",POLICY.fragments);
        progress("graph-assembly");
        let mut boundary=span.start==0;
        if !visit(&path,bytes,&mut |chunk|{
            let end=observed+chunk.len();
            if span.start>observed && span.start<=end {boundary=chunk[span.start-observed-1]==b'\n';}
            let start=span.start.max(observed);
            let stop=span.end.min(end);
            if start<stop {body.extend_from_slice(&chunk[start-observed..stop-observed]);}
            hash.update(chunk);
            observed=end;
        })? {return Err(HeadError::Incomplete);}
        if !boundary || observed as u64!=bytes || hex_lower(&hash.finalize())!=digest {return Err(HeadError::Corrupt);}
        let (dependencies,unavailable)=match scope {
            Some(scope)=>(scope.fragments,scope.notices),
            None=>{
                let mut dependencies=std::collections::BTreeSet::from([head.document["global"].as_str().ok_or(HeadError::Corrupt)?]);
                for (_,owner) in head.document["owners"].as_object().ok_or(HeadError::Corrupt)?.iter(){
                    if cancelled(){return Err(HeadError::Cancelled);}
                    dependencies.insert(owner["fragment"].as_str().ok_or(HeadError::Corrupt)?);
                }
                (dependencies,serde_json::from_str(&unavailable.to_string()).map_err(|_|HeadError::Corrupt)?)
            }
        };
        let maximum_fragment = SCHEMA["definitions"]["Policy"]["const"]["maximumFragmentBytes"].as_u64().ok_or(HeadError::Corrupt)?;
        for digest in dependencies {
            if cancelled() { return Err(HeadError::Cancelled); }
            fragment(&mut visit, digest, maximum_fragment, HeadError::Corrupt, &mut |_|())?;
        }
        let output = render(&body, &head.document, registry, limit as usize, cancelled)?;
        let mut answer=public_catalogue::from_head(files,&head,output,unavailable)?;
        if project.is_some(){answer.modified_ms=None;}
        public_catalogue::finish_read(files,&head,implementation,cancelled,source_holds,answer,report)
    })
}

fn verify_inventories(files:&super::GraphGenerationFiles<'_>,value:&JsonValue,cancelled:&dyn Fn()->bool) -> Result<(),HeadError> {
    use super::inventory::{references,recheck,Limits};
    let rule=&SCHEMA["definitions"]["Policy"]["const"];
    let max=rule["maximumAssemblyInventories"].as_u64().ok_or(HeadError::Corrupt)? as usize;
    let bytes=rule["maximumAssemblyInventoryBytes"].as_u64().ok_or(HeadError::Corrupt)?;
    let leaves=references(value,max).map_err(|_|HeadError::Corrupt)?;
    recheck(files,&leaves,Limits {leaf:bytes,total:bytes},cancelled)
}

#[cfg(test)]
#[test]
fn current_whole_leaves_fresh_pinned_and_selected_graphs_with_their_owner() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/whole-ingress.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let args=serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap();
        let environment=|key:&str|row["environment"][key].as_str().map(str::to_owned);
        let result=requested(&args,&environment,"nx");
        let expected=row["result"].as_str();
        if expected.is_some_and(|value|value.ends_with(".json")) && !cfg!(unix) {
            assert!(result.is_none());
        } else {
            assert_eq!(result.map(|query|query.file.unwrap_or("stdout")),expected,"{row}");
        }
    }
}

#[cfg(test)]
#[test]
fn current_assembly_preserves_the_scope_of_a_stale_read() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/stale-current-assembly.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let output=match row["output"].as_str().unwrap() {
            "whole-stdout"=>OutputScope::WholeStdout,
            "whole-report"=>OutputScope::WholeReport,
            "project-stdout"=>OutputScope::Project {name:"app",report:false},
            "project-report"=>OutputScope::Project {name:"app",report:true},
            _=>panic!("current assembly output"),
        };
        assert_eq!(output.accepts(row["stale"].as_bool().unwrap(),row["heldPublication"]==true),row["accept"].as_bool().unwrap(),"{row}");
    }
}
