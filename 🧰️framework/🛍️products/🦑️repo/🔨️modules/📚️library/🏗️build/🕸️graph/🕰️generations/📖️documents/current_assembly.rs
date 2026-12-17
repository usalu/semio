//! 🧩️ Verifies the readable assembly published with a complete current generation.

use super::{fragment, public_catalogue, read_error, read_head, reserved_visit, HeadError, JsonValue, POLICY, SCHEMA};
#[path="project_scope.rs"]
mod project_scope;
#[path="closure_scope.rs"]
mod closure_scope;
use public_catalogue::{Catalogue, GraphStoreBackend, ReportConsumer};
use semio_framework_hash::{hex_lower, Sha256};
use std::path::Path;
use std::time::Instant;

/// 🧭️ The output selected by an ordinary whole current graph request.
pub struct Request<'a> { pub file:Option<&'a str>, pub project:Option<&'a str>, pub task:Option<&'a str> }

/// 🧾️ Describes the effect that follows a verified current assembly read.
#[derive(Clone, Copy)]
pub enum OutputScope<'a> { WholeStdout, WholeReport, Project { name:&'a str, report:bool }, Frames { names:&'a [&'a str], manifest:&'a std::cell::OnceCell<String> } }

impl<'a> OutputScope<'a> {
    fn accepts(self, stale:bool, held_publication:bool) -> bool {
        !stale || held_publication || matches!(self,Self::WholeStdout | Self::Project {report:false,..} | Self::Frames {..})
    }

    fn project(self) -> Option<&'a str> {
        match self { Self::Project {name,..}=>Some(name), _=>None }
    }

    fn require_manifest(self, digest: &str) -> Result<(), HeadError> {
        if let Self::Frames { manifest, .. } = self {
            if manifest.get_or_init(|| digest.to_owned()).as_str() != digest { return Err(HeadError::Changed); }
        }
        Ok(())
    }
}

/// 📥️ Accepts only an ordinary whole current graph within the existing direct selection.
pub fn requested<'a>(args:&'a [String], environment:&dyn Fn(&str)->Option<String>, default_backend:&str) -> Option<Request<'a>> {
    let rules = &super::worker::wire()["definitions"]["Ingress"]["const"];
    let public_catalogue::Arguments {words,json,file,explicit,backend,..} = public_catalogue::current_arguments(args, environment, default_backend, cfg!(unix), None)?;
    let (project,task)=match words.as_slice(){
        [word] if rules["graphOperation"].as_str()==Some(*word) => (None,None),
        [word,subject,name] if rules["operation"].as_str()==Some(*word) && rules["projectSubject"].as_str()==Some(*subject) && !name.is_empty() => (Some(*name),None),
        [word,target] if (explicit || rules["inputsBackend"].as_str()==Some(backend.as_str())) && !json && file.is_none() && rules["inputsOperation"].as_str()==Some(*word) && task_identity(target) => (None,Some(*target)),
        _=>return None,
    };
    Some(Request {file,project,task})
}

fn task_identity(target:&str) -> bool {
    let parts:Vec<_>=target.split(':').collect();
    (2..=3).contains(&parts.len()) && parts.iter().all(|part|!part.is_empty()) && target.chars().count()<=4096 && !target.chars().any(|value|value.is_whitespace()||value.is_control())
}

#[cfg(unix)]
pub use semio_framework_repo_cache_custody::{publish_existing_report,publish_existing_report_guarded,report_wait_notice,ReportFailure};

/// 🔏️ Projects the ordinary local generation only while its published assembly and Original Store agree.
pub fn read(workspace:&Path, budget:&Path, backend:GraphStoreBackend, output:OutputScope<'_>, deadline:Instant, cancelled:&dyn Fn()->bool,
    progress:&dyn Fn(&str), report:Option<ReportConsumer<'_>>, render:impl FnOnce(&[u8], &JsonValue, &str, usize, &dyn Fn()->bool) -> Result<String,HeadError>) -> Result<Catalogue,HeadError> {
    let (mut answer, moved) = public_catalogue::admitted(workspace, budget, backend, deadline, cancelled, progress, |files, registry, implementation, cancelled, source_holds| {
        let mut visit = reserved_visit(files);
        let mut head = read_head(registry.identity(), implementation, cancelled, &mut visit)?;
        output.require_manifest(&head.digest)?;
        progress("graph-head");
        let receipt = head.document.get("assembly").ok_or_else(||crate::unsupported("assembly-absent"))?;
        head.stale = public_catalogue::sealed_before(head.stale, receipt["registrySource"].as_str(), registry.source_digest());
        if !output.accepts(head.stale,report.is_some()) { return Err(crate::unsupported("stale-for-output")); }
        let project=output.project();
        let receipt = head.document.get("assembly").ok_or_else(||crate::unsupported("assembly-absent"))?;
        if let Some(inventories)=receipt.get("inventories") {
            verify_inventories(files,inventories,cancelled)?;
        }
        progress("graph-inventories");
        let bytes = receipt["bytes"].as_u64().ok_or(HeadError::Corrupt)?;
        let limit = SCHEMA["definitions"]["Policy"]["const"]["maximumAssemblyBytes"].as_u64().ok_or(HeadError::Corrupt)?;
        if bytes == 0 || bytes > limit { return Err(crate::unsupported("assembly-bounds")); }
        let suffix = SCHEMA["definitions"]["Policy"]["const"]["assemblySuffix"].as_str().ok_or(HeadError::Corrupt)?;
        let digest = receipt["sha256"].as_str().ok_or(HeadError::Corrupt)?;
        let registry = receipt["registry"].as_str().ok_or(HeadError::Corrupt)?;
        let unavailable = head.document.get("catalogueUnavailable").ok_or_else(||crate::unsupported("catalogue-unavailable-absent"))?;
        let scope=project.map(|name|project_scope::select(&head.document,name,bytes as usize,cancelled)).transpose()?;
        let frames=match output {
            OutputScope::Frames {names,..}=>Some(closure_scope::select(&head.document,names,bytes as usize,cancelled)?),
            _=>None,
        };
        let path=format!("{}/{digest}{suffix}",POLICY.fragments);
        progress("graph-scope");
        progress("graph-assembly");
        let body=match (&scope,&frames) {
            (_,Some(frames))=>{
                let mut hashes:Vec<_>=(0..=frames.frames.len()).map(|_|Sha256::new()).collect();
                let mut body=Vec::with_capacity(frames.frames.iter().map(|frame|frame.span.len()).sum::<usize>()+frames.end.len());
                let ranges:Vec<_>=frames.frames.iter().map(|frame|frame.span.start as u64..frame.span.end as u64).chain([frames.end.start as u64..frames.end.end as u64]).collect();
                if !files.visit_ranges(&path,bytes,&ranges,&mut |index,chunk|{
                    hashes[index].update(chunk);
                    body.extend_from_slice(chunk);
                }).map_err(read_error)? {return Err(HeadError::Incomplete);}
                let tail=hashes.pop().ok_or(HeadError::Corrupt)?;
                if hashes.into_iter().zip(&frames.frames).any(|(hash,frame)|hex_lower(&hash.finalize())!=frame.digest) || hex_lower(&tail.finalize())!=frames.end_digest {return Err(HeadError::Corrupt);}
                body
            }
            (Some(scope),_)=>{
                let (mut frame,mut tail)=(Sha256::new(),Sha256::new());
                let mut body=Vec::with_capacity(scope.span.len()+scope.end.len());
                let ranges=[scope.span.start as u64..scope.span.end as u64,scope.end.start as u64..scope.end.end as u64];
                if !files.visit_ranges(&path,bytes,&ranges,&mut |index,chunk|{
                    if index==0 {frame.update(chunk);} else {tail.update(chunk);}
                    body.extend_from_slice(chunk);
                }).map_err(read_error)? {return Err(HeadError::Incomplete);}
                if hex_lower(&frame.finalize())!=scope.digest || hex_lower(&tail.finalize())!=scope.end_digest {return Err(HeadError::Corrupt);}
                body
            }
            _=>{
                let mut body=Vec::with_capacity(bytes as usize);
                let mut hash=Sha256::new();
                if !visit(&path,bytes,&mut |chunk|{
                    body.extend_from_slice(chunk);
                    hash.update(chunk);
                })? {return Err(HeadError::Incomplete);}
                if body.len() as u64!=bytes || hex_lower(&hash.finalize())!=digest {return Err(HeadError::Corrupt);}
                body
            }
        };
        let (dependencies,unavailable)=match (scope,frames) {
            (_,Some(frames))=>(frames.fragments,frames.notices),
            (Some(scope),_)=>(scope.fragments,scope.notices),
            _=>{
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
        progress("graph-fragments");
        let rendered = render(&body, &head.document, registry, limit as usize, cancelled)?;
        progress("graph-render");
        let mut answer=public_catalogue::from_head(files,&head,rendered,unavailable)?;
        if project.is_some() || matches!(output,OutputScope::Frames {..}){answer.modified_ms=None;}
        public_catalogue::finish_read(files,&head,implementation,cancelled,source_holds,answer,report)
    })?;
    answer.stale |= moved;
    Ok(answer)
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
fn current_requests_follow_the_language_agnostic_ingress_vectors() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/request-ingress.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let args=serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap();
        let environment=|key:&str|row["environment"][key].as_str().map(str::to_owned);
        let observed=requested(&args,&environment,"nx").map(|request|match (request.project,request.task) {
            (Some(project),_)=>serde_json::json!({"project":project}),
            (_,Some(task))=>serde_json::json!({"task":task}),
            _=>serde_json::json!({"graph":true}),
        });
        assert_eq!(observed,row["expected"].as_object().map(|_|row["expected"].clone()),"{row}");
        assert_eq!(public_catalogue::seals_first(&args,&environment,"nx"),row["seals"]==true,"{row}");
    }
    let rows:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/current-policy-arguments.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let args=serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap();
        assert_eq!(serde_json::json!(public_catalogue::current_policy_arguments(&args)),row["expected"],"{row}");
    }
}

#[cfg(test)]
#[test]
fn current_inputs_select_one_exact_task_under_an_explicit_policy_or_the_semio_backend() {
    let ask=|words:&[&str]|{
        let args:Vec<String>=words.iter().map(|word|(*word).to_owned()).collect();
        requested(&args,&|_|None,"nx").map(|request|(request.task.map(str::to_owned),request.project.map(str::to_owned)))
    };
    assert_eq!(ask(&["inputs","app:build","--graph-policy=current"]),Some((Some("app:build".into()),None)));
    assert_eq!(ask(&["inputs","app:build:release","--graph-policy","current"]),Some((Some("app:build:release".into()),None)));
    assert_eq!(ask(&["inputs","app:build"]),None);
    assert_eq!(ask(&["inputs","app:build","--tool=semio"]),Some((Some("app:build".into()),None)));
    assert_eq!(ask(&["inputs","app:build","--tool","nx"]),None);
    assert_eq!(ask(&["inputs","app:build","--tool=semio","--graph-policy=fresh"]),None);
    assert_eq!(ask(&["inputs","app","--graph-policy=current"]),None);
    assert_eq!(ask(&["inputs","app::build","--graph-policy=current"]),None);
    assert_eq!(ask(&["inputs","app:build","--json","--graph-policy=current"]),None);
    assert_eq!(ask(&["inputs","app:build","--file","x.json","--graph-policy=current"]),None);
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

#[cfg(test)]
#[test]
fn frame_reads_share_one_authenticated_manifest() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/frame-manifest-identity.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let manifest = std::cell::OnceCell::new();
        if let Some(sealed) = row["sealed"].as_str() { manifest.set(sealed.to_owned()).unwrap(); }
        let output = OutputScope::Frames { names: &[], manifest: &manifest };
        for (head, admitted) in row["heads"].as_array().unwrap().iter().zip(row["admitted"].as_array().unwrap()) {
            let expected = if admitted == true { Ok(()) } else { Err(HeadError::Changed) };
            assert_eq!(output.require_manifest(head.as_str().unwrap()), expected, "{row}");
        }
    }
}
