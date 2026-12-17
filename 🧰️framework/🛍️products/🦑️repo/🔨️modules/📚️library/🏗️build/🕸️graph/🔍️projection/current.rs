//! 🗺️ Renders a bounded whole graph from its authenticated current generation.

use semio_framework_repo_graph_generation_reader::{current_assembly, public_catalogue::{Catalogue,GraphStoreBackend,ReportConsumer}};
use std::{cell::OnceCell, io::{self,Write}, path::Path, time::Instant};

pub use current_assembly::{requested,Request};
pub use semio_framework_repo_graph_generation_reader::HeadError;
#[cfg(unix)]
pub use current_assembly::{publish_existing_report,publish_existing_report_guarded,report_wait_notice,ReportFailure};

struct Output { bytes: Vec<u8>, limit:usize }

impl Write for Output {
    fn write(&mut self, data:&[u8]) -> io::Result<usize> {
        if data.len()>self.limit.saturating_sub(self.bytes.len()) { return Err(io::ErrorKind::StorageFull.into()); }
        self.bytes.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

/// 🔑️ Validates the generation and formats the same graph JSON as the existing streamed assembly.
pub fn read(workspace:&Path, budget:&Path, backend:GraphStoreBackend, report:bool, deadline:Instant, cancelled:&dyn Fn()->bool,
    progress:&dyn Fn(&str),publication:Option<ReportConsumer<'_>>) -> Result<Catalogue,HeadError> {
    use current_assembly::OutputScope;
    let scope=if report {OutputScope::WholeReport} else {OutputScope::WholeStdout};
    current_assembly::read(workspace, budget, backend, scope, deadline, cancelled, progress, publication, |frames,manifest,registry,limit,cancelled| {
        let mut output = Output { bytes:Vec::new(),limit };
        super::assembly::reconstruct_current(frames, &mut output, manifest, registry, limit, cancelled)
            .map_err(|status| match status { 130=>HeadError::Cancelled, 2=>HeadError::Corrupt, _=>HeadError::Unsupported })?;
        String::from_utf8(output.bytes).map_err(|_|HeadError::Corrupt)
    })
}

/// 🏷️ Resolves the selected frame under the authenticated generation and its resource leases.
pub fn read_project(workspace:&Path, budget:&Path, backend:GraphStoreBackend, name:&str, report:bool, deadline:Instant,
    cancelled:&dyn Fn()->bool, progress:&dyn Fn(&str),publication:Option<ReportConsumer<'_>>) -> Result<Catalogue,HeadError> {
    current_assembly::read(workspace,budget,backend,current_assembly::OutputScope::Project {name,report},deadline,cancelled,progress,publication,|frame,manifest,_,limit,stop|{
        super::assembly::project_frame::render(frame,manifest,name,limit,stop)
            .map_err(|code|match code {130=>HeadError::Cancelled,2=>HeadError::Corrupt,_=>HeadError::Unsupported})
    })
}

/// 🧭️ The custody manifest admitted to the task projection.
#[derive(Clone, Copy)]
pub enum TaskPlanScope<'a> {
    Current,
    ExactManifestDryRun(&'a str),
}

impl TaskPlanScope<'_> {
    fn manifest(self, dry_run: bool) -> Result<OnceCell<String>, HeadError> {
        match self {
            Self::Current => Ok(OnceCell::new()),
            Self::ExactManifestDryRun(digest) if dry_run && super::assembly::digest(digest) => {
                Ok(OnceCell::from(digest.to_owned()))
            }
            Self::ExactManifestDryRun(_) => Err(HeadError::Unsupported),
        }
    }
}

/// 🗓️ Projects one task and its dependencies from a single authenticated manifest. An exact-manifest request requires a dry run and fails with `Changed` if the custody head differs. Callers requiring fresh source authority also check the returned staleness.
pub fn read_task_plan(workspace:&Path, budget:&Path, backend:GraphStoreBackend, plan:&semio_framework_repo_task_model::run_many_request::pinned_plan::Plan, scope:TaskPlanScope<'_>,
    deadline:Instant, cancelled:&dyn Fn()->bool, progress:&dyn Fn(&str)) -> Result<Catalogue,HeadError> {
    if cancelled() { return Err(HeadError::Cancelled); }
    let single=plan.single.as_ref().ok_or(HeadError::Unsupported)?;
    let manifest=scope.manifest(plan.dry_run)?;
    let execute=!plan.dry_run;
    let mut names=vec![single.project.clone()];
    let cache=std::cell::RefCell::new(super::assembly::task_plan::Cache::default());
    for _ in 0..64 {
        let missing=std::cell::RefCell::new(Vec::new());
        let loaded:Vec<&str>=names.iter().map(String::as_str).collect();
        let read=current_assembly::read(workspace,budget,backend,current_assembly::OutputScope::Frames {names:&loaded,manifest:&manifest},deadline,cancelled,progress,None,|frames,manifest,_,limit,stop|{
            super::assembly::task_plan::render(frames,manifest,single,plan.request.clone(),execute,limit,&missing,&cache,stop)
                .map_err(|code|match code {130=>HeadError::Cancelled,2=>HeadError::Corrupt,_=>HeadError::Unsupported})
        });
        let missing=missing.into_inner();
        if !matches!(read,Err(HeadError::Unsupported)) || missing.is_empty() { return read; }
        names=missing;
    }
    Err(HeadError::Unsupported)
}

/// 📥️ Projects owner-local inputs from the authenticated frame, with the whole current graph as fallback.
pub fn read_task_inputs(workspace:&Path, budget:&Path, backend:GraphStoreBackend, target:&str, deadline:Instant,
    cancelled:&dyn Fn()->bool, progress:&dyn Fn(&str)) -> Result<Catalogue,HeadError> {
    let (project,task)=target.split_once(':').map(|(project,task)|(project.to_owned(),task.split(':').next().unwrap_or_default().to_owned())).ok_or(HeadError::Unsupported)?;
    let scoped = current_assembly::read(workspace, budget, backend,
        current_assembly::OutputScope::Project {name:&project,report:false}, deadline, cancelled, progress, None, |frames,manifest,_,_,stop| {
            super::assembly::task_inputs::render(frames,manifest,&project,&task,target,stop)
        });
    match scoped {
        Ok(answer) => {
            progress("inputs-owner-scoped");
            return Ok(answer);
        }
        Err(HeadError::Unsupported) => {}
        Err(error) => return Err(error),
    }
    current_assembly::read(workspace, budget, backend, current_assembly::OutputScope::WholeStdout, deadline, cancelled, progress, None, |frames,manifest,registry,limit,cancelled| {
        let mut output = Output { bytes:Vec::new(),limit };
        super::assembly::reconstruct_current(frames, &mut output, manifest, registry, limit, cancelled)
            .map_err(|status| match status { 130=>HeadError::Cancelled, 2=>HeadError::Corrupt, _=>HeadError::Unsupported })?;
        let graph:serde_json::Value=serde_json::from_slice(&output.bytes).map_err(|_|HeadError::Corrupt)?;
        let planning=planning_graph(&graph,&project,&task,cancelled)?;
        super::assembly::task_inputs::document(&planning.0,target,&planning.1,&planning.2,cancelled)
    })
}

fn planning_graph(graph:&serde_json::Value, project:&str, task:&str, cancelled:&dyn Fn()->bool) -> Result<(serde_json::Value,Vec<String>,Vec<String>),HeadError> {
    use serde_json::{json,Map,Value};
    let owners=graph["projects"].as_object().ok_or(HeadError::Corrupt)?;
    let (mut projects,mut order,mut targets_order)=(Map::new(),Vec::new(),Vec::<String>::new());
    for (name,owner) in owners {
        if cancelled() { return Err(HeadError::Cancelled); }
        projects.insert(name.clone(),planning_project(owner,&|key|name==project && key==task,&mut targets_order)?);
        order.push(name.clone());
    }
    let dependencies:Vec<Value>=graph["dependencies"].as_array().ok_or(HeadError::Corrupt)?.iter().map(|edge|json!({"source":edge["source"],"target":edge["target"]})).collect();
    let mut result=Map::new();
    result.insert("version".into(),graph["version"].clone());
    result.insert("projects".into(),Value::Object(projects));
    result.insert("dependencies".into(),Value::Array(dependencies));
    if let Some(inputs)=graph.get("namedInputs") { result.insert("namedInputs".into(),inputs.clone()); }
    Ok((Value::Object(result),order,targets_order))
}

/// 🗓️ The planner's view of one project: its dependency, execution-kind and build-mode facts, with the declared inputs of the targets `inputs` selects.
pub(crate) fn planning_project(owner:&serde_json::Value, inputs:&dyn Fn(&str)->bool, targets_order:&mut Vec<String>) -> Result<serde_json::Value,HeadError> {
    use serde_json::{json,Map,Value};
    let mut targets=Map::new();
    for (key,target) in owner["targets"].as_object().ok_or(HeadError::Corrupt)? {
        let mut row=Map::new();
        for field in ["configurations","continuous","defaultConfiguration","dependsOn"] { if let Some(value)=target.get(field) { row.insert(field.into(),value.clone()); } }
        if let Some(execution)=target.get("execution").and_then(Value::as_object) {
            row.insert("execution".into(),Value::Object(["program","command","commands"].into_iter().filter(|key|execution.contains_key(*key)).map(|key|(key.to_owned(),Value::Null)).collect()));
        }
        if inputs(key) { if let Some(inputs)=target.get("inputs") { row.insert("inputs".into(),inputs.clone()); } }
        if let Some(semio)=target["metadata"].get("semio") {
            let mut exposed=json!({"semio":{"buildMode":{}}});
            if let Some(arguments)=semio.get("arguments") { exposed["semio"]["arguments"]=arguments.clone(); }
            if let Some(fixed)=semio["buildMode"].get("fixed") { exposed["semio"]["buildMode"]["fixed"]=fixed.clone(); }
            row.insert("metadata".into(),exposed);
        }
        if !targets_order.contains(key) { targets_order.push(key.clone()); }
        targets.insert(key.clone(),Value::Object(row));
    }
    let mut row=Map::new();
    for field in ["root","tags","namedInputs"] { if let Some(value)=owner.get(field) { row.insert(field.into(),value.clone()); } }
    row.insert("targets".into(),Value::Object(targets));
    Ok(Value::Object(row))
}

#[cfg(test)]
#[test]
fn task_plan_manifest_scope_keeps_the_expected_digest() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/task-plan-scope.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let args: Vec<_> = row["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect();
        let plan = semio_framework_repo_task_model::run_many_request::pinned_plan::Plan::parse_current(&args, None, &|| false).unwrap().unwrap();
        assert_eq!(plan.dry_run, row["dryRun"].as_bool().unwrap(), "{row}");
        let expected = row["manifest"].as_str();
        let scope = expected.map_or(TaskPlanScope::Current, TaskPlanScope::ExactManifestDryRun);
        match scope.manifest(plan.dry_run) {
            Ok(manifest) => {
                assert_eq!(row["admitted"], true, "{row}");
                assert_eq!(manifest.get().map(String::as_str), expected, "{row}");
            }
            Err(error) => {
                assert_eq!(row["admitted"], false, "{row}");
                assert_eq!(error, HeadError::Unsupported, "{row}");
                let result = read_task_plan(Path::new(""), Path::new(""), GraphStoreBackend::Directory, &plan, scope,
                    Instant::now(), &|| false, &|_| panic!("refused plan reached storage"));
                assert!(matches!(result, Err(HeadError::Unsupported)), "{row}");
            }
        }
    }
}
